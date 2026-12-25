//! Daku E-Graph Equality Saturation Superoptimizer (`egg`, POPL 2021)
//!
//! Explores all mathematically equivalent algebraic rewrites simultaneously—eliminating
//! the compiler phase-ordering problem—and extracts the lowest-cost native expression!

use daku_ir::{BinOp, Expr, Program, Stmt};
use egg::{define_language, rewrite, AstSize, Extractor, Id, RecExpr, Rewrite, Runner, Symbol};

define_language! {
    enum DakuMath {
        Num(i64),
        "+" = Add([Id; 2]),
        "-" = Sub([Id; 2]),
        "*" = Mul([Id; 2]),
        "/" = Div([Id; 2]),
        Sym(Symbol),
    }
}

fn rules() -> Vec<Rewrite<DakuMath, ()>> {
    vec![
        // Commutativity
        rewrite!("comm-add"; "(+ ?a ?b)" => "(+ ?b ?a)"),
        rewrite!("comm-mul"; "(* ?a ?b)" => "(* ?b ?a)"),
        // Identity & zero rules
        rewrite!("add-0"; "(+ ?a 0)" => "?a"),
        rewrite!("sub-0"; "(- ?a 0)" => "?a"),
        rewrite!("sub-self"; "(- ?a ?a)" => "0"),
        rewrite!("mul-0"; "(* ?a 0)" => "0"),
        rewrite!("mul-1"; "(* ?a 1)" => "?a"),
        rewrite!("div-1"; "(/ ?a 1)" => "?a"),
        // Factoring (reduces 2 muls + 1 add -> 1 mul + 1 add!)
        rewrite!("factor-add"; "(+ (* ?a ?b) (* ?a ?c))" => "(* ?a (+ ?b ?c))"),
        rewrite!("factor-sub"; "(- (* ?a ?b) (* ?a ?c))" => "(* ?a (- ?b ?c))"),
        // Cancel add/sub
        rewrite!("add-sub-cancel"; "(- (+ ?a ?b) ?b)" => "?a"),
        rewrite!("sub-add-cancel"; "(+ (- ?a ?b) ?b)" => "?a"),
    ]
}

pub fn saturate_program(program: &mut Program) -> usize {
    let mut optimized = 0;
    for f in &mut program.functions {
        for s in &mut f.body {
            optimized += saturate_stmt(s);
        }
    }
    for s in &mut program.top_level {
        optimized += saturate_stmt(s);
    }
    optimized
}

fn saturate_stmt(stmt: &mut Stmt) -> usize {
    match stmt {
        Stmt::VarDecl { init, .. } => saturate_expr(init),
        Stmt::Assign { value, .. } => saturate_expr(value),
        Stmt::MemberSet { value, .. } => saturate_expr(value),
        Stmt::IndexSet { index, value, .. } => saturate_expr(index) + saturate_expr(value),
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            let mut c = saturate_expr(cond);
            for s in then_body {
                c += saturate_stmt(s);
            }
            for s in else_body {
                c += saturate_stmt(s);
            }
            c
        }
        Stmt::While { cond, body } => {
            let mut c = saturate_expr(cond);
            for s in body {
                c += saturate_stmt(s);
            }
            c
        }
        Stmt::Return(Some(e)) | Stmt::Expr(e) => saturate_expr(e),
        Stmt::Return(None) => 0,
    }
}

fn saturate_expr(expr: &mut Expr) -> usize {
    // Only run e-graph saturation on non-trivial pure arithmetic expressions (depth >= 2)
    if !is_egraph_arith(expr) || expr_size(expr) < 5 {
        return 0;
    }
    let mut rec = RecExpr::default();
    let _ = to_recexpr(expr, &mut rec);
    let initial_cost = rec.as_ref().len();

    let runner = Runner::default()
        .with_iter_limit(8)
        .with_node_limit(500)
        .with_expr(&rec)
        .run(&rules());

    let extractor = Extractor::new(&runner.egraph, AstSize);
    let (best_cost, best_expr) = extractor.find_best(runner.roots[0]);

    if best_cost < initial_cost {
        *expr = from_recexpr(&best_expr, Id::from(best_expr.as_ref().len() - 1));
        return 1;
    }
    0
}

fn is_egraph_arith(expr: &Expr) -> bool {
    match expr {
        Expr::Int(_) | Expr::Var(_) => true,
        Expr::Binary { op, left, right }
            if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div) =>
        {
            is_egraph_arith(left) && is_egraph_arith(right)
        }
        _ => false,
    }
}

fn expr_size(expr: &Expr) -> usize {
    match expr {
        Expr::Binary { left, right, .. } => 1 + expr_size(left) + expr_size(right),
        _ => 1,
    }
}

fn to_recexpr(expr: &Expr, rec: &mut RecExpr<DakuMath>) -> Id {
    match expr {
        Expr::Int(n) => rec.add(DakuMath::Num(*n)),
        Expr::Var(name) => rec.add(DakuMath::Sym(Symbol::from(name.as_str()))),
        Expr::Binary { op, left, right } => {
            let l = to_recexpr(left, rec);
            let r = to_recexpr(right, rec);
            match op {
                BinOp::Add => rec.add(DakuMath::Add([l, r])),
                BinOp::Sub => rec.add(DakuMath::Sub([l, r])),
                BinOp::Mul => rec.add(DakuMath::Mul([l, r])),
                BinOp::Div => rec.add(DakuMath::Div([l, r])),
                _ => rec.add(DakuMath::Num(0)),
            }
        }
        _ => rec.add(DakuMath::Num(0)),
    }
}

fn from_recexpr(rec: &RecExpr<DakuMath>, id: Id) -> Expr {
    match &rec[id] {
        DakuMath::Num(n) => Expr::Int(*n),
        DakuMath::Sym(s) => Expr::Var(s.to_string()),
        DakuMath::Add([l, r]) => Expr::Binary {
            op: BinOp::Add,
            left: Box::new(from_recexpr(rec, *l)),
            right: Box::new(from_recexpr(rec, *r)),
        },
        DakuMath::Sub([l, r]) => Expr::Binary {
            op: BinOp::Sub,
            left: Box::new(from_recexpr(rec, *l)),
            right: Box::new(from_recexpr(rec, *r)),
        },
        DakuMath::Mul([l, r]) => Expr::Binary {
            op: BinOp::Mul,
            left: Box::new(from_recexpr(rec, *l)),
            right: Box::new(from_recexpr(rec, *r)),
        },
        DakuMath::Div([l, r]) => Expr::Binary {
            op: BinOp::Div,
            left: Box::new(from_recexpr(rec, *l)),
            right: Box::new(from_recexpr(rec, *r)),
        },
    }
}
