//! Phase 3: Lambda Lifting & Higher-Order Function (HOF) Loop Specialization
//!
//! 1. **Lambda Lifting**: Lifts `const f = (x) => ...` (with captured outer variables!) into
//!    top-level native functions, passing captured variables directly in CPU registers.
//! 2. **HOF Loop Specialization**: Lowers `arr.map(x => ...)`, `arr.filter(x => ...)`,
//!    and `arr.reduce((acc, x) => ..., init)` into zero-allocation inline loops.

use std::collections::{HashMap, HashSet};

use daku_ir::{BinOp, Expr, Function, Param, Program, Stmt, Type};

pub fn lower_closures_and_hofs(program: &mut Program) -> (usize, usize) {
    let mut lifted_count = 0;
    let mut hof_count = 0;
    let mut counter = 0usize;

    // 1. Inline single-expression arrow functions OR lift multi-statement closures
    let mut lifted_funcs = Vec::new();
    let mut lifted_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut inline_map: HashMap<String, (Vec<String>, Expr)> = HashMap::new();

    let mut new_top = Vec::with_capacity(program.top_level.len());
    for stmt in program.top_level.drain(..) {
        if let Stmt::VarDecl {
            ref name,
            init:
                Expr::ArrowFunction {
                    ref params,
                    ref return_type,
                    ref body,
                },
            ..
        } = stmt
        {
            // Fast path: single-expression arrow function -> inline directly at call sites!
            if body.len() == 1 {
                if let Stmt::Return(Some(ret_expr)) = &body[0] {
                    let param_names: Vec<String> = params.iter().map(|p| p.name.clone()).collect();
                    inline_map.insert(name.clone(), (param_names, ret_expr.clone()));
                    lifted_count += 1;
                    continue;
                }
            }

            let param_names: HashSet<String> = params.iter().map(|p| p.name.clone()).collect();
            let mut local_names = param_names.clone();
            let mut captures = Vec::new();
            let mut seen_caps = HashSet::new();
            collect_free_vars_stmts(body, &mut local_names, &mut captures, &mut seen_caps);

            let mut full_params = params.clone();
            for cap in &captures {
                full_params.push(Param {
                    name: cap.clone(),
                    ty: Type::I64,
                });
            }

            lifted_funcs.push(Function {
                name: name.clone(),
                params: full_params,
                return_type: return_type.clone(),
                body: body.clone(),
            });
            lifted_map.insert(name.clone(), captures);
            lifted_count += 1;
            continue;
        }
        new_top.push(stmt);
    }

    // Inline single-expression closures at all call sites
    if !inline_map.is_empty() {
        for stmt in &mut new_top {
            inline_calls_stmt(stmt, &inline_map);
        }
        for f in &mut program.functions {
            for stmt in &mut f.body {
                inline_calls_stmt(stmt, &inline_map);
            }
        }
        for f in &mut lifted_funcs {
            for stmt in &mut f.body {
                inline_calls_stmt(stmt, &inline_map);
            }
        }
    }

    // Rewrite call sites to pass captured variables in registers
    if !lifted_map.is_empty() {
        for stmt in &mut new_top {
            rewrite_lifted_calls_stmt(stmt, &lifted_map);
        }
        for f in &mut program.functions {
            for stmt in &mut f.body {
                rewrite_lifted_calls_stmt(stmt, &lifted_map);
            }
        }
        for f in &mut lifted_funcs {
            for stmt in &mut f.body {
                rewrite_lifted_calls_stmt(stmt, &lifted_map);
            }
        }
    }

    program.functions.extend(lifted_funcs);
    program.top_level = new_top;

    // 2. Fuse chained HOF pipelines (map -> filter -> reduce) with zero intermediate arrays!
    hof_count += fuse_hof_pipelines_block(&mut program.top_level, &mut counter);
    for f in &mut program.functions {
        hof_count += fuse_hof_pipelines_block(&mut f.body, &mut counter);
    }

    // 3. Specialize remaining Higher-Order Array methods (`map`, `filter`, `reduce`) into inline loops
    hof_count += specialize_hofs_block(&mut program.top_level, &mut counter);
    for f in &mut program.functions {
        hof_count += specialize_hofs_block(&mut f.body, &mut counter);
    }

    (lifted_count, hof_count)
}

fn collect_free_vars_stmts(
    stmts: &[Stmt],
    bound: &mut HashSet<String>,
    captures: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    for s in stmts {
        match s {
            Stmt::VarDecl { name, init, .. } => {
                collect_free_vars_expr(init, bound, captures, seen);
                bound.insert(name.clone());
            }
            Stmt::Assign { name, value } => {
                if !bound.contains(name) && seen.insert(name.clone()) {
                    captures.push(name.clone());
                }
                collect_free_vars_expr(value, bound, captures, seen);
            }
            Stmt::MemberSet { obj, value, .. } => {
                collect_free_vars_expr(obj, bound, captures, seen);
                collect_free_vars_expr(value, bound, captures, seen);
            }
            Stmt::IndexSet { arr, index, value } => {
                collect_free_vars_expr(arr, bound, captures, seen);
                collect_free_vars_expr(index, bound, captures, seen);
                collect_free_vars_expr(value, bound, captures, seen);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                collect_free_vars_expr(cond, bound, captures, seen);
                collect_free_vars_stmts(then_body, bound, captures, seen);
                collect_free_vars_stmts(else_body, bound, captures, seen);
            }
            Stmt::While { cond, body } => {
                collect_free_vars_expr(cond, bound, captures, seen);
                collect_free_vars_stmts(body, bound, captures, seen);
            }
            Stmt::Return(Some(e)) | Stmt::Expr(e) => {
                collect_free_vars_expr(e, bound, captures, seen);
            }
            Stmt::Return(None) => {}
        }
    }
}

fn collect_free_vars_expr(
    expr: &Expr,
    bound: &HashSet<String>,
    captures: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match expr {
        Expr::Var(name) => {
            if !bound.contains(name) && seen.insert(name.clone()) {
                captures.push(name.clone());
            }
        }
        Expr::Unary { expr, .. } => collect_free_vars_expr(expr, bound, captures, seen),
        Expr::Binary { left, right, .. } => {
            collect_free_vars_expr(left, bound, captures, seen);
            collect_free_vars_expr(right, bound, captures, seen);
        }
        Expr::Call { args, .. } => {
            for a in args {
                collect_free_vars_expr(a, bound, captures, seen);
            }
        }
        Expr::ObjectLiteral(props) => {
            for (_, v) in props {
                collect_free_vars_expr(v, bound, captures, seen);
            }
        }
        Expr::ArrayLiteral(elems) => {
            for e in elems {
                collect_free_vars_expr(e, bound, captures, seen);
            }
        }
        Expr::MemberGet { obj, .. } => collect_free_vars_expr(obj, bound, captures, seen),
        Expr::IndexGet { arr, index } => {
            collect_free_vars_expr(arr, bound, captures, seen);
            collect_free_vars_expr(index, bound, captures, seen);
        }
        Expr::MethodCall { obj, args, .. } => {
            collect_free_vars_expr(obj, bound, captures, seen);
            for a in args {
                collect_free_vars_expr(a, bound, captures, seen);
            }
        }
        _ => {}
    }
}

fn rewrite_lifted_calls_stmt(stmt: &mut Stmt, lifted: &HashMap<String, Vec<String>>) {
    match stmt {
        Stmt::VarDecl { init, .. } => rewrite_lifted_calls_expr(init, lifted),
        Stmt::Assign { value, .. } => rewrite_lifted_calls_expr(value, lifted),
        Stmt::MemberSet { obj, value, .. } => {
            rewrite_lifted_calls_expr(obj, lifted);
            rewrite_lifted_calls_expr(value, lifted);
        }
        Stmt::IndexSet { arr, index, value } => {
            rewrite_lifted_calls_expr(arr, lifted);
            rewrite_lifted_calls_expr(index, lifted);
            rewrite_lifted_calls_expr(value, lifted);
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            rewrite_lifted_calls_expr(cond, lifted);
            for s in then_body {
                rewrite_lifted_calls_stmt(s, lifted);
            }
            for s in else_body {
                rewrite_lifted_calls_stmt(s, lifted);
            }
        }
        Stmt::While { cond, body } => {
            rewrite_lifted_calls_expr(cond, lifted);
            for s in body {
                rewrite_lifted_calls_stmt(s, lifted);
            }
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => rewrite_lifted_calls_expr(e, lifted),
        Stmt::Return(None) => {}
    }
}

fn rewrite_lifted_calls_expr(expr: &mut Expr, lifted: &HashMap<String, Vec<String>>) {
    match expr {
        Expr::Call { callee, args } => {
            for a in args.iter_mut() {
                rewrite_lifted_calls_expr(a, lifted);
            }
            if let Some(caps) = lifted.get(callee) {
                for cap in caps {
                    args.push(Expr::Var(cap.clone()));
                }
            }
        }
        Expr::Unary { expr, .. } => rewrite_lifted_calls_expr(expr, lifted),
        Expr::Binary { left, right, .. } => {
            rewrite_lifted_calls_expr(left, lifted);
            rewrite_lifted_calls_expr(right, lifted);
        }
        Expr::ObjectLiteral(props) => {
            for (_, v) in props {
                rewrite_lifted_calls_expr(v, lifted);
            }
        }
        Expr::ArrayLiteral(elems) => {
            for e in elems {
                rewrite_lifted_calls_expr(e, lifted);
            }
        }
        Expr::MemberGet { obj, .. } => rewrite_lifted_calls_expr(obj, lifted),
        Expr::IndexGet { arr, index } => {
            rewrite_lifted_calls_expr(arr, lifted);
            rewrite_lifted_calls_expr(index, lifted);
        }
        Expr::MethodCall { obj, args, .. } => {
            rewrite_lifted_calls_expr(obj, lifted);
            for a in args {
                rewrite_lifted_calls_expr(a, lifted);
            }
        }
        _ => {}
    }
}

fn specialize_hofs_block(stmts: &mut Vec<Stmt>, counter: &mut usize) -> usize {
    let mut count = 0;
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts.drain(..) {
        if let Stmt::VarDecl {
            ref name,
            init:
                Expr::MethodCall {
                    ref obj,
                    ref method,
                    ref args,
                },
            ..
        } = stmt
        {
            if method == "map" && args.len() == 1 {
                if let Expr::ArrowFunction { params, body, .. } = &args[0] {
                    if params.len() == 1 {
                        if let Some(Stmt::Return(Some(ret_expr))) = body.first() {
                            let id = *counter;
                            *counter += 1;
                            let idx = format!("__hof_i_{id}");
                            let elem_var = &params[0].name;
                            let elem_expr = Expr::IndexGet {
                                arr: obj.clone(),
                                index: Box::new(Expr::Var(idx.clone())),
                            };
                            let mut mapped = ret_expr.clone();
                            subst_var(&mut mapped, elem_var, &elem_expr);

                            out.push(Stmt::VarDecl {
                                name: name.clone(),
                                ty: Some(Type::Any),
                                init: Expr::ArrayLiteral(vec![]),
                                mutable: true,
                            });
                            out.push(Stmt::VarDecl {
                                name: idx.clone(),
                                ty: Some(Type::I64),
                                init: Expr::Int(0),
                                mutable: true,
                            });
                            out.push(Stmt::While {
                                cond: Expr::Binary {
                                    op: BinOp::Lt,
                                    left: Box::new(Expr::Var(idx.clone())),
                                    right: Box::new(Expr::MemberGet {
                                        obj: obj.clone(),
                                        prop: "length".into(),
                                    }),
                                },
                                body: vec![
                                    Stmt::Expr(Expr::MethodCall {
                                        obj: Box::new(Expr::Var(name.clone())),
                                        method: "push".into(),
                                        args: vec![mapped],
                                    }),
                                    Stmt::Assign {
                                        name: idx.clone(),
                                        value: Expr::Binary {
                                            op: BinOp::Add,
                                            left: Box::new(Expr::Var(idx)),
                                            right: Box::new(Expr::Int(1)),
                                        },
                                    },
                                ],
                            });
                            count += 1;
                            continue;
                        }
                    }
                }
            }

            if method == "filter" && args.len() == 1 {
                if let Expr::ArrowFunction { params, body, .. } = &args[0] {
                    if params.len() == 1 {
                        if let Some(Stmt::Return(Some(pred_expr))) = body.first() {
                            let id = *counter;
                            *counter += 1;
                            let idx = format!("__hof_i_{id}");
                            let val_tmp = format!("__hof_v_{id}");
                            let elem_var = &params[0].name;
                            let mut pred = pred_expr.clone();
                            subst_var(&mut pred, elem_var, &Expr::Var(val_tmp.clone()));

                            out.push(Stmt::VarDecl {
                                name: name.clone(),
                                ty: Some(Type::Any),
                                init: Expr::ArrayLiteral(vec![]),
                                mutable: true,
                            });
                            out.push(Stmt::VarDecl {
                                name: idx.clone(),
                                ty: Some(Type::I64),
                                init: Expr::Int(0),
                                mutable: true,
                            });
                            out.push(Stmt::While {
                                cond: Expr::Binary {
                                    op: BinOp::Lt,
                                    left: Box::new(Expr::Var(idx.clone())),
                                    right: Box::new(Expr::MemberGet {
                                        obj: obj.clone(),
                                        prop: "length".into(),
                                    }),
                                },
                                body: vec![
                                    Stmt::VarDecl {
                                        name: val_tmp.clone(),
                                        ty: None,
                                        init: Expr::IndexGet {
                                            arr: obj.clone(),
                                            index: Box::new(Expr::Var(idx.clone())),
                                        },
                                        mutable: false,
                                    },
                                    Stmt::If {
                                        cond: pred,
                                        then_body: vec![Stmt::Expr(Expr::MethodCall {
                                            obj: Box::new(Expr::Var(name.clone())),
                                            method: "push".into(),
                                            args: vec![Expr::Var(val_tmp)],
                                        })],
                                        else_body: vec![],
                                    },
                                    Stmt::Assign {
                                        name: idx.clone(),
                                        value: Expr::Binary {
                                            op: BinOp::Add,
                                            left: Box::new(Expr::Var(idx)),
                                            right: Box::new(Expr::Int(1)),
                                        },
                                    },
                                ],
                            });
                            count += 1;
                            continue;
                        }
                    }
                }
            }

            if method == "reduce" && args.len() == 2 {
                if let Expr::ArrowFunction { params, body, .. } = &args[0] {
                    if params.len() == 2 {
                        if let Some(Stmt::Return(Some(step_expr))) = body.first() {
                            let id = *counter;
                            *counter += 1;
                            let idx = format!("__hof_i_{id}");
                            let acc_param = &params[0].name;
                            let elem_param = &params[1].name;
                            let elem_expr = Expr::IndexGet {
                                arr: obj.clone(),
                                index: Box::new(Expr::Var(idx.clone())),
                            };
                            let mut step = step_expr.clone();
                            subst_var(&mut step, acc_param, &Expr::Var(name.clone()));
                            subst_var(&mut step, elem_param, &elem_expr);

                            out.push(Stmt::VarDecl {
                                name: name.clone(),
                                ty: Some(Type::I64),
                                init: args[1].clone(),
                                mutable: true,
                            });
                            out.push(Stmt::VarDecl {
                                name: idx.clone(),
                                ty: Some(Type::I64),
                                init: Expr::Int(0),
                                mutable: true,
                            });
                            out.push(Stmt::While {
                                cond: Expr::Binary {
                                    op: BinOp::Lt,
                                    left: Box::new(Expr::Var(idx.clone())),
                                    right: Box::new(Expr::MemberGet {
                                        obj: obj.clone(),
                                        prop: "length".into(),
                                    }),
                                },
                                body: vec![
                                    Stmt::Assign {
                                        name: name.clone(),
                                        value: step,
                                    },
                                    Stmt::Assign {
                                        name: idx.clone(),
                                        value: Expr::Binary {
                                            op: BinOp::Add,
                                            left: Box::new(Expr::Var(idx)),
                                            right: Box::new(Expr::Int(1)),
                                        },
                                    },
                                ],
                            });
                            count += 1;
                            continue;
                        }
                    }
                }
            }
        }
        out.push(stmt);
    }
    *stmts = out;
    count
}

fn subst_var(expr: &mut Expr, target: &str, replacement: &Expr) {
    match expr {
        Expr::Var(v) if v == target => *expr = replacement.clone(),
        Expr::Unary { expr: inner, .. } => subst_var(inner, target, replacement),
        Expr::Binary { left, right, .. } => {
            subst_var(left, target, replacement);
            subst_var(right, target, replacement);
        }
        Expr::Call { args, .. } => {
            for a in args {
                subst_var(a, target, replacement);
            }
        }
        Expr::MemberGet { obj, .. } => subst_var(obj, target, replacement),
        Expr::IndexGet { arr, index } => {
            subst_var(arr, target, replacement);
            subst_var(index, target, replacement);
        }
        Expr::MethodCall { obj, args, .. } => {
            subst_var(obj, target, replacement);
            for a in args {
                subst_var(a, target, replacement);
            }
        }
        _ => {}
    }
}

fn inline_calls_stmt(stmt: &mut Stmt, inline_map: &HashMap<String, (Vec<String>, Expr)>) {
    match stmt {
        Stmt::VarDecl { init, .. } => inline_calls_expr(init, inline_map),
        Stmt::Assign { value, .. } => inline_calls_expr(value, inline_map),
        Stmt::MemberSet { obj, value, .. } => {
            inline_calls_expr(obj, inline_map);
            inline_calls_expr(value, inline_map);
        }
        Stmt::IndexSet { arr, index, value } => {
            inline_calls_expr(arr, inline_map);
            inline_calls_expr(index, inline_map);
            inline_calls_expr(value, inline_map);
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            inline_calls_expr(cond, inline_map);
            for s in then_body {
                inline_calls_stmt(s, inline_map);
            }
            for s in else_body {
                inline_calls_stmt(s, inline_map);
            }
        }
        Stmt::While { cond, body } => {
            inline_calls_expr(cond, inline_map);
            for s in body {
                inline_calls_stmt(s, inline_map);
            }
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => inline_calls_expr(e, inline_map),
        Stmt::Return(None) => {}
    }
}

fn inline_calls_expr(expr: &mut Expr, inline_map: &HashMap<String, (Vec<String>, Expr)>) {
    match expr {
        Expr::Call { callee, args } => {
            for a in args.iter_mut() {
                inline_calls_expr(a, inline_map);
            }
            if let Some((params, body_expr)) = inline_map.get(callee) {
                if params.len() == args.len() {
                    let mut inlined = body_expr.clone();
                    for (p, a) in params.iter().zip(args.iter()) {
                        subst_var(&mut inlined, p, a);
                    }
                    *expr = inlined;
                }
            }
        }
        Expr::Unary { expr: inner, .. } => inline_calls_expr(inner, inline_map),
        Expr::Binary { left, right, .. } => {
            inline_calls_expr(left, inline_map);
            inline_calls_expr(right, inline_map);
        }
        Expr::ObjectLiteral(props) => {
            for (_, v) in props {
                inline_calls_expr(v, inline_map);
            }
        }
        Expr::ArrayLiteral(elems) => {
            for e in elems {
                inline_calls_expr(e, inline_map);
            }
        }
        Expr::MemberGet { obj, .. } => inline_calls_expr(obj, inline_map),
        Expr::IndexGet { arr, index } => {
            inline_calls_expr(arr, inline_map);
            inline_calls_expr(index, inline_map);
        }
        Expr::MethodCall { obj, args, .. } => {
            inline_calls_expr(obj, inline_map);
            for a in args {
                inline_calls_expr(a, inline_map);
            }
        }
        _ => {}
    }
}

/// Fuses non-escaping `let m = arr.map(f); let flt = m.filter(p); let total = flt.reduce(r, init);`
/// into a SINGLE zero-allocation loop over `arr` with hoisted `arr.length` and unboxed `__daku_arr_get_i64`!
fn fuse_hof_pipelines_block(stmts: &mut Vec<Stmt>, counter: &mut usize) -> usize {
    let mut fused = 0;
    let mut i = 0;
    let mut out = Vec::with_capacity(stmts.len());

    while i < stmts.len() {
        if i + 2 < stmts.len() {
            if let Some(fused_stmts) =
                try_fuse_map_filter_reduce(&stmts[i], &stmts[i + 1], &stmts[i + 2], &stmts[i + 3..], counter)
            {
                out.extend(fused_stmts);
                fused += 1;
                i += 3;
                continue;
            }
        }
        out.push(stmts[i].clone());
        i += 1;
    }

    *stmts = out;
    fused
}

fn try_fuse_map_filter_reduce(
    s1: &Stmt,
    s2: &Stmt,
    s3: &Stmt,
    rest: &[Stmt],
    counter: &mut usize,
) -> Option<Vec<Stmt>> {
    // s1: let m = arr.map(x => map_expr);
    let Stmt::VarDecl {
        name: m_name,
        init:
            Expr::MethodCall {
                obj: arr_obj,
                method: m_method,
                args: m_args,
            },
        ..
    } = s1
    else {
        return None;
    };
    if m_method != "map" || m_args.len() != 1 {
        return None;
    }
    let Expr::ArrowFunction {
        params: m_params,
        body: m_body,
        ..
    } = &m_args[0]
    else {
        return None;
    };
    if m_params.len() != 1 {
        return None;
    }
    let Some(Stmt::Return(Some(map_expr))) = m_body.first() else {
        return None;
    };

    // s2: let flt = m.filter(y => pred_expr);
    let Stmt::VarDecl {
        name: f_name,
        init:
            Expr::MethodCall {
                obj: f_obj,
                method: f_method,
                args: f_args,
            },
        ..
    } = s2
    else {
        return None;
    };
    if f_method != "filter" || f_args.len() != 1 {
        return None;
    }
    if !matches!(f_obj.as_ref(), Expr::Var(v) if v == m_name) {
        return None;
    }
    let Expr::ArrowFunction {
        params: f_params,
        body: f_body,
        ..
    } = &f_args[0]
    else {
        return None;
    };
    if f_params.len() != 1 {
        return None;
    }
    let Some(Stmt::Return(Some(pred_expr))) = f_body.first() else {
        return None;
    };

    // s3: let total = flt.reduce((acc, z) => red_expr, init);
    let Stmt::VarDecl {
        name: r_name,
        init:
            Expr::MethodCall {
                obj: r_obj,
                method: r_method,
                args: r_args,
            },
        ..
    } = s3
    else {
        return None;
    };
    if r_method != "reduce" || r_args.len() != 2 {
        return None;
    }
    if !matches!(r_obj.as_ref(), Expr::Var(v) if v == f_name) {
        return None;
    }
    let Expr::ArrowFunction {
        params: r_params,
        body: r_body,
        ..
    } = &r_args[0]
    else {
        return None;
    };
    if r_params.len() != 2 {
        return None;
    }
    let Some(Stmt::Return(Some(red_expr))) = r_body.first() else {
        return None;
    };

    // Ensure intermediate arrays `m_name` and `f_name` are not referenced later
    if stmts_mention_var(rest, m_name) || stmts_mention_var(rest, f_name) {
        return None;
    }

    let id = *counter;
    *counter += 1;
    let idx = format!("__fused_i_{id}");
    let len_var = format!("__fused_len_{id}");
    let mapped_val = format!("__fused_v_{id}");

    // Compute mapped value from unboxed `__daku_arr_get_i64(arr, idx)`
    let mut map_e = map_expr.clone();
    let get_elem = Expr::Call {
        callee: "__daku_arr_get_i64".into(),
        args: vec![*arr_obj.clone(), Expr::Var(idx.clone())],
    };
    subst_var(&mut map_e, &m_params[0].name, &get_elem);

    let mut pred_e = pred_expr.clone();
    subst_var(&mut pred_e, &f_params[0].name, &Expr::Var(mapped_val.clone()));

    let mut red_e = red_expr.clone();
    subst_var(&mut red_e, &r_params[0].name, &Expr::Var(r_name.clone()));
    subst_var(&mut red_e, &r_params[1].name, &Expr::Var(mapped_val.clone()));

    Some(vec![
        Stmt::VarDecl {
            name: r_name.clone(),
            ty: Some(Type::I64),
            init: r_args[1].clone(),
            mutable: true,
        },
        Stmt::VarDecl {
            name: len_var.clone(),
            ty: Some(Type::I64),
            init: Expr::MemberGet {
                obj: arr_obj.clone(),
                prop: "length".into(),
            },
            mutable: false,
        },
        Stmt::VarDecl {
            name: idx.clone(),
            ty: Some(Type::I64),
            init: Expr::Int(0),
            mutable: true,
        },
        Stmt::While {
            cond: Expr::Binary {
                op: BinOp::Lt,
                left: Box::new(Expr::Var(idx.clone())),
                right: Box::new(Expr::Var(len_var)),
            },
            body: vec![
                Stmt::VarDecl {
                    name: mapped_val,
                    ty: Some(Type::I64),
                    init: map_e,
                    mutable: false,
                },
                Stmt::If {
                    cond: pred_e,
                    then_body: vec![Stmt::Assign {
                        name: r_name.clone(),
                        value: red_e,
                    }],
                    else_body: vec![],
                },
                Stmt::Assign {
                    name: idx.clone(),
                    value: Expr::Binary {
                        op: BinOp::Add,
                        left: Box::new(Expr::Var(idx)),
                        right: Box::new(Expr::Int(1)),
                    },
                },
            ],
        },
    ])
}

fn stmts_mention_var(stmts: &[Stmt], target: &str) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::VarDecl { init, .. } => expr_mentions_var(init, target),
        Stmt::Assign { name, value } => name == target || expr_mentions_var(value, target),
        Stmt::MemberSet { obj, value, .. } => {
            expr_mentions_var(obj, target) || expr_mentions_var(value, target)
        }
        Stmt::IndexSet { arr, index, value } => {
            expr_mentions_var(arr, target)
                || expr_mentions_var(index, target)
                || expr_mentions_var(value, target)
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            expr_mentions_var(cond, target)
                || stmts_mention_var(then_body, target)
                || stmts_mention_var(else_body, target)
        }
        Stmt::While { cond, body } => {
            expr_mentions_var(cond, target) || stmts_mention_var(body, target)
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => expr_mentions_var(e, target),
        Stmt::Return(None) => false,
    })
}

fn expr_mentions_var(expr: &Expr, target: &str) -> bool {
    match expr {
        Expr::Var(v) => v == target,
        Expr::Unary { expr, .. } => expr_mentions_var(expr, target),
        Expr::Binary { left, right, .. } => {
            expr_mentions_var(left, target) || expr_mentions_var(right, target)
        }
        Expr::Call { args, .. } => args.iter().any(|a| expr_mentions_var(a, target)),
        Expr::ObjectLiteral(props) => props.iter().any(|(_, v)| expr_mentions_var(v, target)),
        Expr::ArrayLiteral(elems) => elems.iter().any(|e| expr_mentions_var(e, target)),
        Expr::MemberGet { obj, .. } => expr_mentions_var(obj, target),
        Expr::IndexGet { arr, index } => {
            expr_mentions_var(arr, target) || expr_mentions_var(index, target)
        }
        Expr::MethodCall { obj, args, .. } => {
            expr_mentions_var(obj, target) || args.iter().any(|a| expr_mentions_var(a, target))
        }
        _ => false,
    }
}
