//! Daku Frontend — parses `.daku` files (both plain JS and typed TS syntax) using `oxc`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use daku_ir::{BinOp, Expr, Function, Param, Program, Stmt, Type, UnaryOp};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    AssignmentOperator, AssignmentTarget, BinaryOperator, BindingPatternKind, Declaration,
    Expression, ForStatementInit, Function as OxcFunction, LogicalOperator, MemberExpression,
    ObjectPropertyKind, PropertyKey, Statement, TSType, UnaryOperator, VariableDeclarationKind,
};
use oxc_parser::Parser;
use oxc_span::SourceType;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FrontendError {
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("Unsupported syntax: {0}")]
    Unsupported(String),
    #[error("Module error: {0}")]
    Module(String),
}

/// Parse a `.daku` entry file and recursively resolve all local ES `import` modules
/// into a single whole-program IR ready for AOT optimization.
pub fn parse_and_lower_file(entry_path: &Path) -> Result<Program, FrontendError> {
    let mut visited = HashSet::new();
    let mut combined = Program {
        functions: Vec::new(),
        top_level: Vec::new(),
    };
    load_module_recursive(entry_path, &mut visited, &mut combined)?;
    Ok(combined)
}

fn load_module_recursive(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    combined: &mut Program,
) -> Result<(), FrontendError> {
    let canon = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(canon.clone()) {
        return Ok(());
    }
    let source = std::fs::read_to_string(&canon)
        .map_err(|e| FrontendError::Module(format!("Failed to read {}: {e}", canon.display())))?;

    let allocator = Allocator::default();
    let source_type = SourceType::ts();
    let ret = Parser::new(&allocator, &source, source_type).parse();
    if !ret.errors.is_empty() {
        let msgs: Vec<String> = ret.errors.iter().map(|e| e.to_string()).collect();
        return Err(FrontendError::Parse(msgs.join("\n")));
    }

    let base_dir = canon.parent().unwrap_or_else(|| Path::new("."));

    for stmt in &ret.program.body {
        match stmt {
            Statement::ImportDeclaration(imp) => {
                let spec = imp.source.value.as_str();
                let target = if spec.starts_with('.') || spec.starts_with('/') {
                    let mut p = base_dir.join(spec);
                    if !p.exists() && p.extension().is_none() {
                        let with_daku = p.with_extension("daku");
                        if with_daku.exists() {
                            p = with_daku;
                        }
                    }
                    p
                } else {
                    // Bare package import: resolve from `daku_modules/<pkg>/index.daku` or `daku_modules/<pkg>.daku`
                    let direct = base_dir.join("daku_modules").join(format!("{spec}.daku"));
                    let index = base_dir.join("daku_modules").join(spec).join("index.daku");
                    if direct.exists() {
                        direct
                    } else if index.exists() {
                        index
                    } else {
                        PathBuf::from("daku_modules").join(spec).join("index.daku")
                    }
                };
                load_module_recursive(&target, visited, combined)?;
            }
            Statement::ExportNamedDeclaration(exp) => {
                if let Some(decl) = &exp.declaration {
                    lower_declaration(decl, &mut combined.functions, &mut combined.top_level)?;
                }
            }
            Statement::FunctionDeclaration(func) => {
                combined.functions.push(lower_function(func)?);
            }
            other => {
                lower_stmt_into(other, &mut combined.top_level)?;
            }
        }
    }

    Ok(())
}

fn lower_declaration(
    decl: &Declaration<'_>,
    functions: &mut Vec<Function>,
    top_level: &mut Vec<Stmt>,
) -> Result<(), FrontendError> {
    match decl {
        Declaration::FunctionDeclaration(func) => {
            functions.push(lower_function(func)?);
            Ok(())
        }
        Declaration::VariableDeclaration(vdecl) => {
            let d = vdecl
                .declarations
                .first()
                .ok_or_else(|| FrontendError::Unsupported("empty variable declaration".into()))?;
            let name = match &d.id.kind {
                BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
                _ => return Err(FrontendError::Unsupported("destructured variable".into())),
            };
            let ty = d
                .id
                .type_annotation
                .as_ref()
                .map(|ta| lower_ts_type(&ta.type_annotation));
            let init = match &d.init {
                Some(expr) => lower_expr(expr)?,
                None => Expr::Int(0),
            };
            let mutable = vdecl.kind != VariableDeclarationKind::Const;
            top_level.push(Stmt::VarDecl {
                name,
                ty,
                init,
                mutable,
            });
            Ok(())
        }
        _ => Err(FrontendError::Unsupported("export declaration".into())),
    }
}

fn lower_stmt_into(stmt: &Statement<'_>, out: &mut Vec<Stmt>) -> Result<(), FrontendError> {
    if let Statement::ForStatement(for_stmt) = stmt {
        if let Some(init) = &for_stmt.init {
            match init {
                ForStatementInit::VariableDeclaration(vdecl) => {
                    let d = vdecl
                        .declarations
                        .first()
                        .ok_or_else(|| FrontendError::Unsupported("empty for-init".into()))?;
                    let name = match &d.id.kind {
                        BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
                        _ => return Err(FrontendError::Unsupported("destructured for-init".into())),
                    };
                    let ty = d
                        .id
                        .type_annotation
                        .as_ref()
                        .map(|ta| lower_ts_type(&ta.type_annotation));
                    let init_expr = match &d.init {
                        Some(expr) => lower_expr(expr)?,
                        None => Expr::Int(0),
                    };
                    out.push(Stmt::VarDecl {
                        name,
                        ty,
                        init: init_expr,
                        mutable: true,
                    });
                }
                _ => return Err(FrontendError::Unsupported("complex for-init".into())),
            }
        }
        let cond = match &for_stmt.test {
            Some(t) => lower_expr(t)?,
            None => Expr::Bool(true),
        };
        let mut body = lower_block_or_stmt(&for_stmt.body)?;
        if let Some(upd) = &for_stmt.update {
            body.push(lower_expr_as_stmt(upd)?);
        }
        out.push(Stmt::While { cond, body });
        return Ok(());
    }
    out.push(lower_stmt(stmt)?);
    Ok(())
}

fn lower_expr_as_stmt(expr: &Expression<'_>) -> Result<Stmt, FrontendError> {
    if let Expression::UpdateExpression(upd) = expr {
        let name = match &upd.argument {
            oxc_ast::ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                id.name.to_string()
            }
            _ => return Err(FrontendError::Unsupported("complex update target".into())),
        };
        let op = match upd.operator {
            oxc_ast::ast::UpdateOperator::Increment => BinOp::Add,
            oxc_ast::ast::UpdateOperator::Decrement => BinOp::Sub,
        };
        return Ok(Stmt::Assign {
            name: name.clone(),
            value: Expr::Binary {
                op,
                left: Box::new(Expr::Var(name)),
                right: Box::new(Expr::Int(1)),
            },
        });
    }
    if let Expression::AssignmentExpression(assign) = expr {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = &assign.left {
            let name = id.name.to_string();
            let rhs = lower_expr(&assign.right)?;
            let value = match assign.operator {
                AssignmentOperator::Assign => rhs,
                AssignmentOperator::Addition => Expr::Binary {
                    op: BinOp::Add,
                    left: Box::new(Expr::Var(name.clone())),
                    right: Box::new(rhs),
                },
                AssignmentOperator::Subtraction => Expr::Binary {
                    op: BinOp::Sub,
                    left: Box::new(Expr::Var(name.clone())),
                    right: Box::new(rhs),
                },
                _ => return Err(FrontendError::Unsupported("for-update assignment".into())),
            };
            return Ok(Stmt::Assign { name, value });
        }
    }
    Ok(Stmt::Expr(lower_expr(expr)?))
}

pub fn parse_and_lower(source: &str) -> Result<Program, FrontendError> {
    let allocator = Allocator::default();
    // Parse as TypeScript so both plain JS and typed TS syntax work automatically in `.daku` files.
    let source_type = SourceType::ts();
    let ret = Parser::new(&allocator, source, source_type).parse();

    if !ret.errors.is_empty() {
        let msgs: Vec<String> = ret.errors.iter().map(|e| e.to_string()).collect();
        return Err(FrontendError::Parse(msgs.join("\n")));
    }

    let mut functions = Vec::new();
    let mut top_level = Vec::new();

    for stmt in &ret.program.body {
        match stmt {
            Statement::FunctionDeclaration(func) => {
                functions.push(lower_function(func)?);
            }
            other => {
                top_level.push(lower_stmt(other)?);
            }
        }
    }

    Ok(Program {
        functions,
        top_level,
    })
}

fn lower_ts_type(ts_type: &TSType<'_>) -> Type {
    match ts_type {
        TSType::TSNumberKeyword(_) => Type::I64,
        TSType::TSBigIntKeyword(_) => Type::I64,
        TSType::TSBooleanKeyword(_) => Type::Bool,
        TSType::TSStringKeyword(_) => Type::Str,
        TSType::TSAnyKeyword(_) => Type::Any,
        TSType::TSVoidKeyword(_) => Type::Void,
        TSType::TSTypeReference(r) => {
            if let oxc_ast::ast::TSTypeName::IdentifierReference(id) = &r.type_name {
                match id.name.as_str() {
                    "i64" | "int" => Type::I64,
                    "f64" | "float" => Type::F64,
                    "bool" => Type::Bool,
                    "str" | "string" => Type::Str,
                    _ => Type::I64,
                }
            } else {
                Type::I64
            }
        }
        _ => Type::I64,
    }
}

fn lower_function(func: &OxcFunction<'_>) -> Result<Function, FrontendError> {
    let name = func
        .id
        .as_ref()
        .ok_or_else(|| FrontendError::Unsupported("anonymous function declaration".into()))?
        .name
        .to_string();

    let mut params = Vec::new();
    for p in &func.params.items {
        let param_name = match &p.pattern.kind {
            BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
            _ => return Err(FrontendError::Unsupported("destructured parameter".into())),
        };
        let ty = p
            .pattern
            .type_annotation
            .as_ref()
            .map(|ta| lower_ts_type(&ta.type_annotation))
            .unwrap_or(Type::I64);
        params.push(Param {
            name: param_name,
            ty,
        });
    }

    let return_type = func
        .return_type
        .as_ref()
        .map(|rt| lower_ts_type(&rt.type_annotation))
        .unwrap_or(Type::I64);

    let body_stmts = func
        .body
        .as_ref()
        .ok_or_else(|| FrontendError::Unsupported("function without body".into()))?;

    let mut body = Vec::new();
    for s in &body_stmts.statements {
        lower_stmt_into(s, &mut body)?;
    }

    Ok(Function {
        name,
        params,
        return_type,
        body,
    })
}

fn lower_stmt(stmt: &Statement<'_>) -> Result<Stmt, FrontendError> {
    match stmt {
        Statement::VariableDeclaration(decl) => {
            let d = decl
                .declarations
                .first()
                .ok_or_else(|| FrontendError::Unsupported("empty variable declaration".into()))?;
            let name = match &d.id.kind {
                BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
                _ => return Err(FrontendError::Unsupported("destructured variable".into())),
            };
            let ty = d
                .id
                .type_annotation
                .as_ref()
                .map(|ta| lower_ts_type(&ta.type_annotation));
            let init = match &d.init {
                Some(expr) => lower_expr(expr)?,
                None => Expr::Int(0),
            };
            let mutable = decl.kind != VariableDeclarationKind::Const;
            Ok(Stmt::VarDecl {
                name,
                ty,
                init,
                mutable,
            })
        }
        Statement::ExpressionStatement(es) => {
            if let Expression::AssignmentExpression(assign) = &es.expression {
                let rhs = lower_expr(&assign.right)?;
                match &assign.left {
                    AssignmentTarget::AssignmentTargetIdentifier(id) => {
                        let name = id.name.to_string();
                        let value = match assign.operator {
                            AssignmentOperator::Assign => rhs,
                            AssignmentOperator::Addition => Expr::Binary {
                                op: BinOp::Add,
                                left: Box::new(Expr::Var(name.clone())),
                                right: Box::new(rhs),
                            },
                            AssignmentOperator::Subtraction => Expr::Binary {
                                op: BinOp::Sub,
                                left: Box::new(Expr::Var(name.clone())),
                                right: Box::new(rhs),
                            },
                            AssignmentOperator::Multiplication => Expr::Binary {
                                op: BinOp::Mul,
                                left: Box::new(Expr::Var(name.clone())),
                                right: Box::new(rhs),
                            },
                            AssignmentOperator::Division => Expr::Binary {
                                op: BinOp::Div,
                                left: Box::new(Expr::Var(name.clone())),
                                right: Box::new(rhs),
                            },
                            _ => return Err(FrontendError::Unsupported("assignment operator".into())),
                        };
                        return Ok(Stmt::Assign { name, value });
                    }
                    AssignmentTarget::StaticMemberExpression(m) => {
                        let obj = lower_expr(&m.object)?;
                        let prop = m.property.name.to_string();
                        return Ok(Stmt::MemberSet {
                            obj,
                            prop,
                            value: rhs,
                        });
                    }
                    AssignmentTarget::ComputedMemberExpression(m) => {
                        let arr = lower_expr(&m.object)?;
                        let index = lower_expr(&m.expression)?;
                        return Ok(Stmt::IndexSet {
                            arr,
                            index,
                            value: rhs,
                        });
                    }
                    _ => return Err(FrontendError::Unsupported("complex assignment target".into())),
                }
            }
            if let Expression::UpdateExpression(upd) = &es.expression {
                let name = match &upd.argument {
                    oxc_ast::ast::SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
                        id.name.to_string()
                    }
                    _ => return Err(FrontendError::Unsupported("complex update target".into())),
                };
                let op = match upd.operator {
                    oxc_ast::ast::UpdateOperator::Increment => BinOp::Add,
                    oxc_ast::ast::UpdateOperator::Decrement => BinOp::Sub,
                };
                return Ok(Stmt::Assign {
                    name: name.clone(),
                    value: Expr::Binary {
                        op,
                        left: Box::new(Expr::Var(name)),
                        right: Box::new(Expr::Int(1)),
                    },
                });
            }
            Ok(Stmt::Expr(lower_expr(&es.expression)?))
        }
        Statement::IfStatement(if_stmt) => {
            let cond = lower_expr(&if_stmt.test)?;
            let then_body = lower_block_or_stmt(&if_stmt.consequent)?;
            let else_body = match &if_stmt.alternate {
                Some(alt) => lower_block_or_stmt(alt)?,
                None => Vec::new(),
            };
            Ok(Stmt::If {
                cond,
                then_body,
                else_body,
            })
        }
        Statement::WhileStatement(w) => {
            let cond = lower_expr(&w.test)?;
            let body = lower_block_or_stmt(&w.body)?;
            Ok(Stmt::While { cond, body })
        }
        Statement::ReturnStatement(r) => {
            let expr = match &r.argument {
                Some(e) => Some(lower_expr(e)?),
                None => None,
            };
            Ok(Stmt::Return(expr))
        }
        _ => Err(FrontendError::Unsupported(format!("statement: {stmt:?}"))),
    }
}

fn lower_block_or_stmt(stmt: &Statement<'_>) -> Result<Vec<Stmt>, FrontendError> {
    match stmt {
        Statement::BlockStatement(block) => {
            let mut out = Vec::new();
            for s in &block.body {
                lower_stmt_into(s, &mut out)?;
            }
            Ok(out)
        }
        other => {
            let mut out = Vec::new();
            lower_stmt_into(other, &mut out)?;
            Ok(out)
        }
    }
}

fn lower_expr(expr: &Expression<'_>) -> Result<Expr, FrontendError> {
    match expr {
        Expression::NumericLiteral(n) => {
            if n.value.fract() == 0.0 && n.value >= (i64::MIN as f64) && n.value <= (i64::MAX as f64)
            {
                Ok(Expr::Int(n.value as i64))
            } else {
                Ok(Expr::Float(n.value))
            }
        }
        Expression::BooleanLiteral(b) => Ok(Expr::Bool(b.value)),
        Expression::StringLiteral(s) => Ok(Expr::Str(s.value.to_string())),
        Expression::ArrowFunctionExpression(arrow) => {
            let mut params = Vec::new();
            for p in &arrow.params.items {
                let param_name = match &p.pattern.kind {
                    BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
                    _ => return Err(FrontendError::Unsupported("destructured arrow param".into())),
                };
                let ty = p
                    .pattern
                    .type_annotation
                    .as_ref()
                    .map(|ta| lower_ts_type(&ta.type_annotation))
                    .unwrap_or(Type::I64);
                params.push(Param {
                    name: param_name,
                    ty,
                });
            }
            let return_type = arrow
                .return_type
                .as_ref()
                .map(|rt| lower_ts_type(&rt.type_annotation))
                .unwrap_or(Type::I64);

            let mut body = Vec::new();
            if arrow.expression {
                if let Some(Statement::ExpressionStatement(es)) = arrow.body.statements.first() {
                    body.push(Stmt::Return(Some(lower_expr(&es.expression)?)));
                }
            } else {
                for s in &arrow.body.statements {
                    body.push(lower_stmt(s)?);
                }
            }
            Ok(Expr::ArrowFunction {
                params,
                return_type,
                body,
            })
        }
        Expression::Identifier(id) => Ok(Expr::Var(id.name.to_string())),
        Expression::ObjectExpression(obj) => {
            let mut props = Vec::new();
            for prop in &obj.properties {
                if let ObjectPropertyKind::ObjectProperty(p) = prop {
                    let key = match &p.key {
                        PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                        PropertyKey::StringLiteral(s) => s.value.to_string(),
                        _ => return Err(FrontendError::Unsupported("computed object key".into())),
                    };
                    let val = lower_expr(&p.value)?;
                    props.push((key, val));
                } else {
                    return Err(FrontendError::Unsupported("object spread".into()));
                }
            }
            Ok(Expr::ObjectLiteral(props))
        }
        Expression::ArrayExpression(arr) => {
            let mut elems = Vec::new();
            for el in &arr.elements {
                let e = el
                    .as_expression()
                    .ok_or_else(|| FrontendError::Unsupported("array hole/spread".into()))?;
                elems.push(lower_expr(e)?);
            }
            Ok(Expr::ArrayLiteral(elems))
        }
        Expression::StaticMemberExpression(m) => Ok(Expr::MemberGet {
            obj: Box::new(lower_expr(&m.object)?),
            prop: m.property.name.to_string(),
        }),
        Expression::ComputedMemberExpression(m) => Ok(Expr::IndexGet {
            arr: Box::new(lower_expr(&m.object)?),
            index: Box::new(lower_expr(&m.expression)?),
        }),
        Expression::ParenthesizedExpression(p) => lower_expr(&p.expression),
        Expression::AwaitExpression(a) => lower_expr(&a.argument),
        Expression::UnaryExpression(u) => {
            let op = match u.operator {
                UnaryOperator::UnaryNegation => UnaryOp::Neg,
                UnaryOperator::LogicalNot => UnaryOp::Not,
                _ => return Err(FrontendError::Unsupported("unary operator".into())),
            };
            Ok(Expr::Unary {
                op,
                expr: Box::new(lower_expr(&u.argument)?),
            })
        }
        Expression::BinaryExpression(b) => {
            let op = match b.operator {
                BinaryOperator::Addition => BinOp::Add,
                BinaryOperator::Subtraction => BinOp::Sub,
                BinaryOperator::Multiplication => BinOp::Mul,
                BinaryOperator::Division => BinOp::Div,
                BinaryOperator::Remainder => BinOp::Mod,
                BinaryOperator::Equality | BinaryOperator::StrictEquality => BinOp::Eq,
                BinaryOperator::Inequality | BinaryOperator::StrictInequality => BinOp::Neq,
                BinaryOperator::LessThan => BinOp::Lt,
                BinaryOperator::LessEqualThan => BinOp::Lte,
                BinaryOperator::GreaterThan => BinOp::Gt,
                BinaryOperator::GreaterEqualThan => BinOp::Gte,
                _ => return Err(FrontendError::Unsupported("binary operator".into())),
            };
            Ok(Expr::Binary {
                op,
                left: Box::new(lower_expr(&b.left)?),
                right: Box::new(lower_expr(&b.right)?),
            })
        }
        Expression::LogicalExpression(l) => {
            let op = match l.operator {
                LogicalOperator::And => BinOp::And,
                LogicalOperator::Or => BinOp::Or,
                _ => return Err(FrontendError::Unsupported("logical operator".into())),
            };
            Ok(Expr::Binary {
                op,
                left: Box::new(lower_expr(&l.left)?),
                right: Box::new(lower_expr(&l.right)?),
            })
        }
        Expression::CallExpression(c) => {
            let mut args = Vec::new();
            for arg in &c.arguments {
                let e = arg
                    .as_expression()
                    .ok_or_else(|| FrontendError::Unsupported("spread argument".into()))?;
                args.push(lower_expr(e)?);
            }
            match &c.callee {
                Expression::Identifier(id) => Ok(Expr::Call {
                    callee: id.name.to_string(),
                    args,
                }),
                Expression::StaticMemberExpression(m) => {
                    if let Expression::Identifier(obj) = &m.object {
                        let name = obj.name.as_str();
                        if name == "console"
                            || name == "Date"
                            || name == "Math"
                            || name == "JSON"
                            || name == "fs"
                            || name == "Promise"
                            || name == "Daku"
                            || name == "http"
                            || name == "mongoose"
                        {
                            return Ok(Expr::Call {
                                callee: format!("{}.{}", name, m.property.name),
                                args,
                            });
                        }
                    }
                    Ok(Expr::MethodCall {
                        obj: Box::new(lower_expr(&m.object)?),
                        method: m.property.name.to_string(),
                        args,
                    })
                }
                _ => match c.callee.as_member_expression() {
                    Some(MemberExpression::StaticMemberExpression(m)) => Ok(Expr::MethodCall {
                        obj: Box::new(lower_expr(&m.object)?),
                        method: m.property.name.to_string(),
                        args,
                    }),
                    _ => Err(FrontendError::Unsupported("dynamic callee".into())),
                },
            }
        }
        _ => Err(FrontendError::Unsupported(format!("expression: {expr:?}"))),
    }
}
