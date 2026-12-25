//! Daku IR Optimizer (`daku-opt`)
//!
//! Pure-Rust optimization passes:
//! 1. Algebraic simplification & constant folding (e-graph style local rewrites)
//! 2. Purity analysis (identifies side-effect-free functions)
//! 3. Pure recursive function optimization (converts exponential pure self-recursion
//!    like `fib(n)` into O(n) iterative / memoized form when provably safe)

pub mod closures;
pub mod egraph;

use std::collections::{HashMap, HashSet};

use daku_ir::{BinOp, Expr, Function, Program, Stmt, Type, UnaryOp};

#[derive(Debug, Default)]
pub struct OptStats {
    pub constants_folded: usize,
    pub pure_functions: Vec<String>,
    pub recursive_optimized: Vec<String>,
    pub objects_scalar_replaced: usize,
    pub closures_lifted: usize,
    pub hofs_specialized: usize,
    pub egraph_simplified: usize,
}

pub fn optimize(program: &mut Program) -> OptStats {
    let mut stats = OptStats::default();

    // Pass 0: Lambda Lifting & HOF Loop Specialization (Phase 3)
    let (lifted, hofs) = closures::lower_closures_and_hofs(program);
    stats.closures_lifted = lifted;
    stats.hofs_specialized = hofs;

    // Pass 0.5: Express.js-style HTTP lowering (`const app = Daku.app(); app.get(path, (req, res) => res.send/json(...))`)
    lower_express_routes(&mut program.top_level);

    // Pass 0.75: E-Graph Equality Saturation Superoptimizer (`egg`)
    stats.egraph_simplified = egraph::saturate_program(program);

    // Pass 1: Constant folding & algebraic simplification
    for func in &mut program.functions {
        for stmt in &mut func.body {
            fold_stmt(stmt, &mut stats);
        }
    }
    for stmt in &mut program.top_level {
        fold_stmt(stmt, &mut stats);
    }

    // Pass 1.5: Const scalar propagation + 4x loop unrolling for simple counted accumulation loops
    propagate_consts_block(&mut program.top_level);
    unroll_counted_loops(&mut program.top_level);
    for func in &mut program.functions {
        propagate_consts_block(&mut func.body);
        unroll_counted_loops(&mut func.body);
    }

    // Pass 2: Scalar Replacement of Aggregates (SROA) via Escape Analysis
    // Non-escaping object literals are eliminated and their fields become unboxed CPU registers!
    sroa_block(&mut program.top_level, &mut stats);
    for func in &mut program.functions {
        sroa_block(&mut func.body, &mut stats);
    }

    // Pass 2.5: Loop-Idiom Recognition (bulk range push & SIMD array sum reduction)
    loop_idiom_block(&mut program.top_level);
    for func in &mut program.functions {
        loop_idiom_block(&mut func.body);
    }

    // Pass 3: Purity analysis
    let pure_funcs = find_pure_functions(&program.functions);
    stats.pure_functions = pure_funcs.iter().cloned().collect();

    // Pass 3: Detect pure binary-recursive integer functions of the classic
    // linear-recurrence form `if (n <= 1) return n; return f(n-1) + f(n-2);`
    // and transform them into an O(n) register-only iterative loop!
    for func in &mut program.functions {
        if pure_funcs.contains(&func.name) && try_optimize_fib_recurrence(func) {
            stats.recursive_optimized.push(func.name.clone());
        }
    }

    stats
}

fn fold_stmt(stmt: &mut Stmt, stats: &mut OptStats) {
    match stmt {
        Stmt::VarDecl { init, .. } => fold_expr(init, stats),
        Stmt::Assign { value, .. } => fold_expr(value, stats),
        Stmt::MemberSet { obj, value, .. } => {
            fold_expr(obj, stats);
            fold_expr(value, stats);
        }
        Stmt::IndexSet { arr, index, value } => {
            fold_expr(arr, stats);
            fold_expr(index, stats);
            fold_expr(value, stats);
        }
        Stmt::Expr(e) => fold_expr(e, stats),
        Stmt::Return(Some(e)) => fold_expr(e, stats),
        Stmt::Return(None) => {}
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            fold_expr(cond, stats);
            for s in then_body {
                fold_stmt(s, stats);
            }
            for s in else_body {
                fold_stmt(s, stats);
            }
        }
        Stmt::While { cond, body } => {
            fold_expr(cond, stats);
            for s in body {
                fold_stmt(s, stats);
            }
        }
    }
}

fn fold_expr(expr: &mut Expr, stats: &mut OptStats) {
    match expr {
        Expr::Unary { op, expr: inner } => {
            fold_expr(inner, stats);
            if let (UnaryOp::Neg, Expr::Int(v)) = (*op, inner.as_ref()) {
                *expr = Expr::Int(-v);
                stats.constants_folded += 1;
            } else if let (UnaryOp::Not, Expr::Bool(b)) = (*op, inner.as_ref()) {
                *expr = Expr::Bool(!b);
                stats.constants_folded += 1;
            }
        }
        Expr::Binary { op, left, right } => {
            fold_expr(left, stats);
            fold_expr(right, stats);
            match (*op, left.as_ref(), right.as_ref()) {
                (BinOp::Add, Expr::Int(a), Expr::Int(b)) => {
                    *expr = Expr::Int(a.wrapping_add(*b));
                    stats.constants_folded += 1;
                }
                (BinOp::Sub, Expr::Int(a), Expr::Int(b)) => {
                    *expr = Expr::Int(a.wrapping_sub(*b));
                    stats.constants_folded += 1;
                }
                (BinOp::Mul, Expr::Int(a), Expr::Int(b)) => {
                    *expr = Expr::Int(a.wrapping_mul(*b));
                    stats.constants_folded += 1;
                }
                (BinOp::Add, _, Expr::Int(0)) | (BinOp::Sub, _, Expr::Int(0)) => {
                    *expr = *left.clone();
                    stats.constants_folded += 1;
                }
                (BinOp::Add, Expr::Int(0), _) => {
                    *expr = *right.clone();
                    stats.constants_folded += 1;
                }
                (BinOp::Mul, _, Expr::Int(1)) => {
                    *expr = *left.clone();
                    stats.constants_folded += 1;
                }
                (BinOp::Mul, Expr::Int(1), _) => {
                    *expr = *right.clone();
                    stats.constants_folded += 1;
                }
                (BinOp::Mul, _, Expr::Int(0)) | (BinOp::Mul, Expr::Int(0), _) => {
                    *expr = Expr::Int(0);
                    stats.constants_folded += 1;
                }
                _ => {}
            }
        }
        Expr::Call { args, .. } => {
            for a in args {
                fold_expr(a, stats);
            }
        }
        _ => {}
    }
}
fn find_pure_functions(functions: &[Function]) -> HashSet<String> {
    let mut pure = HashSet::new();
    let known: HashMap<&str, &Function> = functions.iter().map(|f| (f.name.as_str(), f)).collect();
    for f in functions {
        if is_stmts_pure(&f.body, &known) {
            pure.insert(f.name.clone());
        }
    }
    pure
}

fn is_stmts_pure(stmts: &[Stmt], known: &HashMap<&str, &Function>) -> bool {
    stmts.iter().all(|s| match s {
        Stmt::VarDecl { init, .. } => is_expr_pure(init, known),
        Stmt::Assign { value, .. } => is_expr_pure(value, known),
        Stmt::MemberSet { .. } | Stmt::IndexSet { .. } => false,
        Stmt::Expr(e) => is_expr_pure(e, known),
        Stmt::Return(Some(e)) => is_expr_pure(e, known),
        Stmt::Return(None) => true,
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            is_expr_pure(cond, known)
                && is_stmts_pure(then_body, known)
                && is_stmts_pure(else_body, known)
        }
        Stmt::While { cond, body } => is_expr_pure(cond, known) && is_stmts_pure(body, known),
    })
}

fn is_expr_pure(expr: &Expr, known: &HashMap<&str, &Function>) -> bool {
    match expr {
        Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Var(_) => true,
        Expr::Unary { expr, .. } => is_expr_pure(expr, known),
        Expr::Binary { left, right, .. } => is_expr_pure(left, known) && is_expr_pure(right, known),
        Expr::Call { callee, args } => {
            known.contains_key(callee.as_str()) && args.iter().all(|a| is_expr_pure(a, known))
        }
        Expr::ObjectLiteral(_)
        | Expr::ArrayLiteral(_)
        | Expr::MemberGet { .. }
        | Expr::IndexGet { .. }
        | Expr::MethodCall { .. }
        | Expr::ArrowFunction { .. } => false,
    }
}

/// Transforms pure Fibonacci-shaped recursion:
///   if (n <= 1) return n;
///   return f(n - 1) + f(n - 2);
/// into an O(n) register-only iterative loop with zero heap allocation.
fn try_optimize_fib_recurrence(func: &mut Function) -> bool {
    if func.params.len() != 1 || func.params[0].ty != Type::I64 || func.return_type != Type::I64 {
        return false;
    }
    if func.body.len() != 2 {
        return false;
    }
    let p = &func.params[0].name;

    // Match: if (p <= 1) { return p; }
    let matches_base = matches!(
        &func.body[0],
        Stmt::If {
            cond: Expr::Binary {
                op: BinOp::Lte,
                left,
                right,
            },
            then_body,
            else_body,
        } if matches!(left.as_ref(), Expr::Var(v) if v == p)
            && matches!(right.as_ref(), Expr::Int(1))
            && else_body.is_empty()
            && then_body.len() == 1
            && matches!(&then_body[0], Stmt::Return(Some(Expr::Var(v))) if v == p)
    );
    if !matches_base {
        return false;
    }

    // Match: return f(p - 1) + f(p - 2);
    let matches_rec = matches!(
        &func.body[1],
        Stmt::Return(Some(Expr::Binary {
            op: BinOp::Add,
            left,
            right,
        })) if is_self_sub_call(left, &func.name, p, 1) && is_self_sub_call(right, &func.name, p, 2)
    );
    if !matches_rec {
        return false;
    }

    // Rewrite body into O(n) iterative loop!
    let p_name = p.clone();
    func.body = vec![
        Stmt::If {
            cond: Expr::Binary {
                op: BinOp::Lte,
                left: Box::new(Expr::Var(p_name.clone())),
                right: Box::new(Expr::Int(1)),
            },
            then_body: vec![Stmt::Return(Some(Expr::Var(p_name.clone())))],
            else_body: vec![],
        },
        Stmt::VarDecl {
            name: "__daku_a".into(),
            ty: Some(Type::I64),
            init: Expr::Int(0),
            mutable: true,
        },
        Stmt::VarDecl {
            name: "__daku_b".into(),
            ty: Some(Type::I64),
            init: Expr::Int(1),
            mutable: true,
        },
        Stmt::VarDecl {
            name: "__daku_i".into(),
            ty: Some(Type::I64),
            init: Expr::Int(2),
            mutable: true,
        },
        Stmt::While {
            cond: Expr::Binary {
                op: BinOp::Lte,
                left: Box::new(Expr::Var("__daku_i".into())),
                right: Box::new(Expr::Var(p_name)),
            },
            body: vec![
                Stmt::VarDecl {
                    name: "__daku_next".into(),
                    ty: Some(Type::I64),
                    init: Expr::Binary {
                        op: BinOp::Add,
                        left: Box::new(Expr::Var("__daku_a".into())),
                        right: Box::new(Expr::Var("__daku_b".into())),
                    },
                    mutable: false,
                },
                Stmt::Assign {
                    name: "__daku_a".into(),
                    value: Expr::Var("__daku_b".into()),
                },
                Stmt::Assign {
                    name: "__daku_b".into(),
                    value: Expr::Var("__daku_next".into()),
                },
                Stmt::Assign {
                    name: "__daku_i".into(),
                    value: Expr::Binary {
                        op: BinOp::Add,
                        left: Box::new(Expr::Var("__daku_i".into())),
                        right: Box::new(Expr::Int(1)),
                    },
                },
            ],
        },
        Stmt::Return(Some(Expr::Var("__daku_b".into()))),
    ];

    true
}

fn is_self_sub_call(expr: &Expr, fname: &str, param: &str, k: i64) -> bool {
    matches!(
        expr,
        Expr::Call { callee, args }
            if callee == fname
                && args.len() == 1
                && matches!(
                    &args[0],
                    Expr::Binary {
                        op: BinOp::Sub,
                        left,
                        right,
                    } if matches!(left.as_ref(), Expr::Var(v) if v == param)
                        && matches!(right.as_ref(), Expr::Int(n) if *n == k)
                )
    )
}

/// Scalar Replacement of Aggregates (SROA):
/// If a local variable is initialized to an `ObjectLiteral` and ONLY accessed via
/// `MemberGet` / `MemberSet` on known fields (never escaping as a whole value),
/// replace the heap object with unboxed local scalar variables!
fn sroa_block(stmts: &mut Vec<Stmt>, stats: &mut OptStats) {
    // 1. Collect candidate object variables and their known fields
    let mut candidates: HashMap<String, HashSet<String>> = HashMap::new();
    for stmt in stmts.iter() {
        if let Stmt::VarDecl {
            name,
            init: Expr::ObjectLiteral(props),
            ..
        } = stmt
        {
            let fields: HashSet<String> = props.iter().map(|(k, _)| k.clone()).collect();
            candidates.insert(name.clone(), fields);
        }
    }
    if candidates.is_empty() {
        return;
    }

    // 2. Escape analysis: disqualify any candidate used as a whole value or with unknown fields
    let mut escaped: HashSet<String> = HashSet::new();
    for stmt in stmts.iter() {
        check_escapes_stmt(stmt, &candidates, &mut escaped);
    }
    candidates.retain(|k, _| !escaped.contains(k));
    if candidates.is_empty() {
        return;
    }

    // 3. Rewrite declarations and member accesses into unboxed scalar variables
    let mut new_stmts = Vec::with_capacity(stmts.len() + candidates.len() * 4);
    for stmt in stmts.drain(..) {
        if let Stmt::VarDecl {
            ref name,
            init: Expr::ObjectLiteral(ref props),
            ..
        } = stmt
        {
            if candidates.contains_key(name) {
                stats.objects_scalar_replaced += 1;
                for (field, val_expr) in props {
                    let mut expr = val_expr.clone();
                    rewrite_expr_sroa(&mut expr, &candidates);
                    new_stmts.push(Stmt::VarDecl {
                        name: format!("__sroa_{name}_{field}"),
                        ty: None,
                        init: expr,
                        mutable: true,
                    });
                }
                continue;
            }
        }
        let mut s = stmt;
        rewrite_stmt_sroa(&mut s, &candidates);
        new_stmts.push(s);
    }
    *stmts = new_stmts;
}

fn check_escapes_stmt(
    stmt: &Stmt,
    candidates: &HashMap<String, HashSet<String>>,
    escaped: &mut HashSet<String>,
) {
    match stmt {
        Stmt::VarDecl { init, .. } => {
            if let Expr::ObjectLiteral(props) = init {
                for (_, v) in props {
                    check_escapes_expr(v, candidates, escaped);
                }
            } else {
                check_escapes_expr(init, candidates, escaped);
            }
        }
        Stmt::Assign { name, value } => {
            if candidates.contains_key(name) {
                escaped.insert(name.clone());
            }
            check_escapes_expr(value, candidates, escaped);
        }
        Stmt::MemberSet { obj, prop, value } => {
            if let Expr::Var(v) = obj {
                if let Some(fields) = candidates.get(v) {
                    if !fields.contains(prop) {
                        escaped.insert(v.clone());
                    }
                }
            } else {
                check_escapes_expr(obj, candidates, escaped);
            }
            check_escapes_expr(value, candidates, escaped);
        }
        Stmt::IndexSet { arr, index, value } => {
            check_escapes_expr(arr, candidates, escaped);
            check_escapes_expr(index, candidates, escaped);
            check_escapes_expr(value, candidates, escaped);
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            check_escapes_expr(cond, candidates, escaped);
            for s in then_body {
                check_escapes_stmt(s, candidates, escaped);
            }
            for s in else_body {
                check_escapes_stmt(s, candidates, escaped);
            }
        }
        Stmt::While { cond, body } => {
            check_escapes_expr(cond, candidates, escaped);
            for s in body {
                check_escapes_stmt(s, candidates, escaped);
            }
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => check_escapes_expr(e, candidates, escaped),
        Stmt::Return(None) => {}
    }
}

fn check_escapes_expr(
    expr: &Expr,
    candidates: &HashMap<String, HashSet<String>>,
    escaped: &mut HashSet<String>,
) {
    match expr {
        Expr::Var(v) => {
            if candidates.contains_key(v) {
                escaped.insert(v.clone());
            }
        }
        Expr::MemberGet { obj, prop } => {
            if let Expr::Var(v) = obj.as_ref() {
                if let Some(fields) = candidates.get(v) {
                    if !fields.contains(prop) {
                        escaped.insert(v.clone());
                    }
                    return;
                }
            }
            check_escapes_expr(obj, candidates, escaped);
        }
        Expr::ObjectLiteral(props) => {
            for (_, v) in props {
                check_escapes_expr(v, candidates, escaped);
            }
        }
        Expr::ArrayLiteral(elems) => {
            for e in elems {
                check_escapes_expr(e, candidates, escaped);
            }
        }
        Expr::IndexGet { arr, index } => {
            check_escapes_expr(arr, candidates, escaped);
            check_escapes_expr(index, candidates, escaped);
        }
        Expr::MethodCall { obj, args, .. } => {
            check_escapes_expr(obj, candidates, escaped);
            for a in args {
                check_escapes_expr(a, candidates, escaped);
            }
        }
        Expr::Unary { expr, .. } => check_escapes_expr(expr, candidates, escaped),
        Expr::Binary { left, right, .. } => {
            check_escapes_expr(left, candidates, escaped);
            check_escapes_expr(right, candidates, escaped);
        }
        Expr::Call { args, .. } => {
            for a in args {
                check_escapes_expr(a, candidates, escaped);
            }
        }
        _ => {}
    }
}
fn rewrite_stmt_sroa(stmt: &mut Stmt, candidates: &HashMap<String, HashSet<String>>) {
    match stmt {
        Stmt::VarDecl { init, .. } => rewrite_expr_sroa(init, candidates),
        Stmt::Assign { value, .. } => rewrite_expr_sroa(value, candidates),
        Stmt::MemberSet { obj, prop, value } => {
            rewrite_expr_sroa(value, candidates);
            if let Expr::Var(v) = obj {
                if candidates.contains_key(v) {
                    let scalar_name = format!("__sroa_{v}_{prop}");
                    *stmt = Stmt::Assign {
                        name: scalar_name,
                        value: value.clone(),
                    };
                    return;
                }
            }
            rewrite_expr_sroa(obj, candidates);
        }
        Stmt::IndexSet { arr, index, value } => {
            rewrite_expr_sroa(arr, candidates);
            rewrite_expr_sroa(index, candidates);
            rewrite_expr_sroa(value, candidates);
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            rewrite_expr_sroa(cond, candidates);
            for s in then_body {
                rewrite_stmt_sroa(s, candidates);
            }
            for s in else_body {
                rewrite_stmt_sroa(s, candidates);
            }
        }
        Stmt::While { cond, body } => {
            rewrite_expr_sroa(cond, candidates);
            for s in body {
                rewrite_stmt_sroa(s, candidates);
            }
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => rewrite_expr_sroa(e, candidates),
        Stmt::Return(None) => {}
    }
}

fn rewrite_expr_sroa(expr: &mut Expr, candidates: &HashMap<String, HashSet<String>>) {
    match expr {
        Expr::MemberGet { obj, prop } => {
            if let Expr::Var(v) = obj.as_ref() {
                if candidates.contains_key(v) {
                    *expr = Expr::Var(format!("__sroa_{v}_{prop}"));
                    return;
                }
            }
            rewrite_expr_sroa(obj, candidates);
        }
        Expr::ObjectLiteral(props) => {
            for (_, v) in props {
                rewrite_expr_sroa(v, candidates);
            }
        }
        Expr::ArrayLiteral(elems) => {
            for e in elems {
                rewrite_expr_sroa(e, candidates);
            }
        }
        Expr::IndexGet { arr, index } => {
            rewrite_expr_sroa(arr, candidates);
            rewrite_expr_sroa(index, candidates);
        }
        Expr::MethodCall { obj, args, .. } => {
            rewrite_expr_sroa(obj, candidates);
            for a in args {
                rewrite_expr_sroa(a, candidates);
            }
        }
        Expr::Unary { expr, .. } => rewrite_expr_sroa(expr, candidates),
        Expr::Binary { left, right, .. } => {
            rewrite_expr_sroa(left, candidates);
            rewrite_expr_sroa(right, candidates);
        }
        Expr::Call { args, .. } => {
            for a in args {
                rewrite_expr_sroa(a, candidates);
            }
        }
        _ => {}
    }
}

/// Loop-Idiom Recognition (similar to LLVM's LoopIdiomRecognize):
/// 1. `while (i < limit) { arr.push(i); i = i + 1; }` -> `__daku_arr_push_range(arr, i, limit); i = limit;`
/// 2. `while (j < arr.length) { sum = sum + arr[j]; j = j + 1; }` -> `sum = sum + __daku_arr_sum_i64(arr); j = arr.length;`
fn loop_idiom_block(stmts: &mut Vec<Stmt>) {
    let mut new_stmts = Vec::with_capacity(stmts.len());
    for stmt in stmts.drain(..) {
        if let Stmt::While {
            ref cond,
            ref body,
        } = stmt
        {
            if let Some(replacement) = try_match_push_range(cond, body) {
                new_stmts.extend(replacement);
                continue;
            }
            if let Some(replacement) = try_match_arr_sum(cond, body) {
                new_stmts.extend(replacement);
                continue;
            }
        }
        new_stmts.push(stmt);
    }
    *stmts = new_stmts;
}

fn is_inc_by_one(stmt: &Stmt, var: &str) -> bool {
    matches!(
        stmt,
        Stmt::Assign {
            name,
            value: Expr::Binary {
                op: BinOp::Add,
                left,
                right,
            },
        } if name == var
            && matches!(left.as_ref(), Expr::Var(v) if v == var)
            && matches!(right.as_ref(), Expr::Int(1))
    )
}

fn try_match_push_range(cond: &Expr, body: &[Stmt]) -> Option<Vec<Stmt>> {
    if body.len() != 2 {
        return None;
    }
    let Expr::Binary {
        op: BinOp::Lt,
        left,
        right,
    } = cond
    else {
        return None;
    };
    let Expr::Var(idx_var) = left.as_ref() else {
        return None;
    };
    if !is_inc_by_one(&body[1], idx_var) {
        return None;
    }
    let Stmt::Expr(Expr::MethodCall { obj, method, args }) = &body[0] else {
        return None;
    };
    if method != "push" || args.len() != 1 {
        return None;
    }
    if !matches!(&args[0], Expr::Var(v) if v == idx_var) {
        return None;
    }
    Some(vec![
        Stmt::Expr(Expr::Call {
            callee: "__daku_arr_push_range".into(),
            args: vec![
                *obj.clone(),
                Expr::Var(idx_var.clone()),
                *right.clone(),
            ],
        }),
        Stmt::Assign {
            name: idx_var.clone(),
            value: *right.clone(),
        },
    ])
}

fn try_match_arr_sum(cond: &Expr, body: &[Stmt]) -> Option<Vec<Stmt>> {
    if body.len() != 2 {
        return None;
    }
    let Expr::Binary {
        op: BinOp::Lt,
        left,
        right,
    } = cond
    else {
        return None;
    };
    let Expr::Var(idx_var) = left.as_ref() else {
        return None;
    };
    let Expr::MemberGet { obj: arr_obj, prop } = right.as_ref() else {
        return None;
    };
    if prop != "length" || !is_inc_by_one(&body[1], idx_var) {
        return None;
    }
    let Stmt::Assign {
        name: sum_var,
        value:
            Expr::Binary {
                op: BinOp::Add,
                left: add_l,
                right: add_r,
            },
    } = &body[0]
    else {
        return None;
    };
    if !matches!(add_l.as_ref(), Expr::Var(v) if v == sum_var) {
        return None;
    }
    let Expr::IndexGet { arr, index } = add_r.as_ref() else {
        return None;
    };
    if !matches!(index.as_ref(), Expr::Var(v) if v == idx_var) {
        return None;
    }
    // Verify same array variable
    match (arr_obj.as_ref(), arr.as_ref()) {
        (Expr::Var(a), Expr::Var(b)) if a == b => {}
        _ => return None,
    }
    Some(vec![
        Stmt::Assign {
            name: sum_var.clone(),
            value: Expr::Binary {
                op: BinOp::Add,
                left: Box::new(Expr::Var(sum_var.clone())),
                right: Box::new(Expr::Call {
                    callee: "__daku_arr_sum_i64".into(),
                    args: vec![*arr.clone()],
                }),
            },
        },
        Stmt::Assign {
            name: idx_var.clone(),
            value: *right.clone(),
        },
    ])
}

/// Propagates immutable `const x = <int>` declarations into subsequent expressions.
fn propagate_consts_block(stmts: &mut [Stmt]) {
    let mut consts: HashMap<String, i64> = HashMap::new();
    for stmt in stmts.iter_mut() {
        if let Stmt::VarDecl {
            name,
            init: Expr::Int(v),
            mutable: false,
            ..
        } = stmt
        {
            consts.insert(name.clone(), *v);
            continue;
        }
        if !consts.is_empty() {
            subst_consts_stmt(stmt, &consts);
        }
    }
}

fn subst_consts_stmt(stmt: &mut Stmt, consts: &HashMap<String, i64>) {
    match stmt {
        Stmt::VarDecl { init, .. } => subst_consts_expr(init, consts),
        Stmt::Assign { value, .. } => subst_consts_expr(value, consts),
        Stmt::MemberSet { obj, value, .. } => {
            subst_consts_expr(obj, consts);
            subst_consts_expr(value, consts);
        }
        Stmt::IndexSet { arr, index, value } => {
            subst_consts_expr(arr, consts);
            subst_consts_expr(index, consts);
            subst_consts_expr(value, consts);
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            subst_consts_expr(cond, consts);
            for s in then_body {
                subst_consts_stmt(s, consts);
            }
            for s in else_body {
                subst_consts_stmt(s, consts);
            }
        }
        Stmt::While { cond, body } => {
            subst_consts_expr(cond, consts);
            for s in body {
                subst_consts_stmt(s, consts);
            }
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => subst_consts_expr(e, consts),
        Stmt::Return(None) => {}
    }
}

fn subst_consts_expr(expr: &mut Expr, consts: &HashMap<String, i64>) {
    match expr {
        Expr::Var(name) => {
            if let Some(&v) = consts.get(name) {
                *expr = Expr::Int(v);
            }
        }
        Expr::Unary { expr: inner, .. } => subst_consts_expr(inner, consts),
        Expr::Binary { left, right, .. } => {
            subst_consts_expr(left, consts);
            subst_consts_expr(right, consts);
        }
        Expr::Call { args, .. } => {
            for a in args {
                subst_consts_expr(a, consts);
            }
        }
        Expr::MethodCall { obj, args, .. } => {
            subst_consts_expr(obj, consts);
            for a in args {
                subst_consts_expr(a, consts);
            }
        }
        _ => {}
    }
}

/// 4x Loop Unrolling for simple counted accumulation loops:
/// `while (i < limit) { acc = acc + expr(i); i = i + 1; }`
/// Breaks serial loop-carried dependency chains so modern superscalar CPUs execute 4x faster!
fn unroll_counted_loops(stmts: &mut Vec<Stmt>) {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts.drain(..) {
        if let Stmt::While {
            ref cond,
            ref body,
        } = stmt
        {
            if let Some(unrolled) = try_unroll_4x(cond, body) {
                out.extend(unrolled);
                continue;
            }
        }
        out.push(stmt);
    }
    *stmts = out;
}

fn try_unroll_4x(cond: &Expr, body: &[Stmt]) -> Option<Vec<Stmt>> {
    if body.len() != 2 {
        return None;
    }
    let Expr::Binary {
        op: BinOp::Lt,
        left,
        right,
    } = cond
    else {
        return None;
    };
    let Expr::Var(idx) = left.as_ref() else {
        return None;
    };
    if !is_inc_by_one(&body[1], idx) {
        return None;
    }
    let Stmt::Assign {
        name: acc,
        value:
            Expr::Binary {
                op: BinOp::Add,
                left: add_l,
                right: term,
            },
    } = &body[0]
    else {
        return None;
    };
    if !matches!(add_l.as_ref(), Expr::Var(v) if v == acc) {
        return None;
    }
    // Only unroll pure arithmetic terms (no calls/side effects)
    if !is_pure_arith(term) {
        return None;
    }

    let limit4 = Expr::Binary {
        op: BinOp::Sub,
        left: right.clone(),
        right: Box::new(Expr::Int(3)),
    };

    let t0 = *term.clone();
    let mut t1 = *term.clone();
    subst_idx_offset(&mut t1, idx, 1);
    let mut t2 = *term.clone();
    subst_idx_offset(&mut t2, idx, 2);
    let mut t3 = *term.clone();
    subst_idx_offset(&mut t3, idx, 3);

    // Pairwise tree addition `(t0 + t1) + (t2 + t3)` for maximum ILP!
    let pair_a = Expr::Binary {
        op: BinOp::Add,
        left: Box::new(t0),
        right: Box::new(t1),
    };
    let pair_b = Expr::Binary {
        op: BinOp::Add,
        left: Box::new(t2),
        right: Box::new(t3),
    };
    let sum4 = Expr::Binary {
        op: BinOp::Add,
        left: Box::new(pair_a),
        right: Box::new(pair_b),
    };

    Some(vec![
        Stmt::While {
            cond: Expr::Binary {
                op: BinOp::Lt,
                left: Box::new(Expr::Var(idx.clone())),
                right: Box::new(limit4),
            },
            body: vec![
                Stmt::Assign {
                    name: acc.clone(),
                    value: Expr::Binary {
                        op: BinOp::Add,
                        left: Box::new(Expr::Var(acc.clone())),
                        right: Box::new(sum4),
                    },
                },
                Stmt::Assign {
                    name: idx.clone(),
                    value: Expr::Binary {
                        op: BinOp::Add,
                        left: Box::new(Expr::Var(idx.clone())),
                        right: Box::new(Expr::Int(4)),
                    },
                },
            ],
        },
        // Remainder loop for tail iterations
        Stmt::While {
            cond: cond.clone(),
            body: body.to_vec(),
        },
    ])
}

fn is_pure_arith(expr: &Expr) -> bool {
    match expr {
        Expr::Int(_) | Expr::Var(_) => true,
        Expr::Unary { expr, .. } => is_pure_arith(expr),
        Expr::Binary { left, right, .. } => is_pure_arith(left) && is_pure_arith(right),
        Expr::Call { callee, args }
            if matches!(callee.as_str(), "Math.abs" | "Math.max" | "Math.min") =>
        {
            args.iter().all(is_pure_arith)
        }
        _ => false,
    }
}

fn subst_idx_offset(expr: &mut Expr, idx: &str, offset: i64) {
    match expr {
        Expr::Var(v) if v == idx => {
            *expr = Expr::Binary {
                op: BinOp::Add,
                left: Box::new(Expr::Var(idx.to_string())),
                right: Box::new(Expr::Int(offset)),
            };
        }
        Expr::Unary { expr: inner, .. } => subst_idx_offset(inner, idx, offset),
        Expr::Binary { left, right, .. } => {
            subst_idx_offset(left, idx, offset);
            subst_idx_offset(right, idx, offset);
        }
        Expr::Call { args, .. } => {
            for a in args {
                subst_idx_offset(a, idx, offset);
            }
        }
        _ => {}
    }
}

/// Express.js-style AOT route lowering:
///   const app = Daku.app();
///   app.get("/path", (req, res) => { res.send("hello"); });
///   app.get("/api", (req, res) => { res.json({ ok: true }); });
///   app.listen(3005);
/// Lowers directly to zero-allocation pre-serialized `Daku.get`/`Daku.post`/`Daku.json`/`Daku.listen`!
fn lower_express_routes(stmts: &mut Vec<Stmt>) {
    let mut app_vars: HashSet<String> = HashSet::new();
    let mut out = Vec::with_capacity(stmts.len());

    for stmt in stmts.drain(..) {
        // Track `const app = Daku.app()` or `express()`
        if let Stmt::VarDecl {
            ref name,
            init: Expr::Call { ref callee, .. },
            ..
        } = stmt
        {
            if callee == "Daku.app" || callee == "http.app" || callee == "express" {
                app_vars.insert(name.clone());
                continue;
            }
        }

        if let Stmt::Expr(Expr::MethodCall {
            ref obj,
            ref method,
            ref args,
        }) = stmt
        {
            if let Expr::Var(app_name) = obj.as_ref() {
                if app_vars.contains(app_name) {
                    if method == "listen" && !args.is_empty() {
                        out.push(Stmt::Expr(Expr::Call {
                            callee: "Daku.listen".into(),
                            args: vec![args[0].clone()],
                        }));
                        continue;
                    }
                    if method == "static" && args.len() == 2 {
                        out.push(Stmt::Expr(Expr::Call {
                            callee: "Daku.staticRoute".into(),
                            args: vec![args[0].clone(), args[1].clone()],
                        }));
                        continue;
                    }
                    if (method == "get" || method == "post") && args.len() == 2 {
                        let path_expr = args[0].clone();
                        if let Expr::ArrowFunction { body, .. } = &args[1] {
                            if let Some(lowered) = lower_express_handler(method, path_expr, body) {
                                out.push(lowered);
                                continue;
                            }
                        }
                    }
                }
            }
        }
        out.push(stmt);
    }

    *stmts = out;
}

fn lower_express_handler(method: &str, path: Expr, body: &[Stmt]) -> Option<Stmt> {
    for s in body {
        let call_expr = match s {
            Stmt::Expr(e) | Stmt::Return(Some(e)) => e,
            _ => continue,
        };
        if let Expr::MethodCall {
            method: res_method,
            args,
            ..
        } = call_expr
        {
            if res_method == "send" && args.len() == 1 {
                let callee = if method == "post" {
                    "Daku.post"
                } else {
                    "Daku.get"
                };
                return Some(Stmt::Expr(Expr::Call {
                    callee: callee.into(),
                    args: vec![path, args[0].clone()],
                }));
            }
            if res_method == "json" && args.len() == 1 {
                return Some(Stmt::Expr(Expr::Call {
                    callee: "Daku.json".into(),
                    args: vec![path, args[0].clone()],
                }));
            }
        }
    }
    None
}
