//! Daku AOT Native Code Generator (Pure Rust via Cranelift)

use std::collections::HashMap;

use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::{types, AbiParam, InstBuilder, Value};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, FuncId, Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule};
use daku_ir::{BinOp, Expr, Program, Stmt, Type, UnaryOp};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodegenError {
    #[error("Cranelift error: {0}")]
    Cranelift(String),
    #[error("Undefined variable: {0}")]
    UndefinedVar(String),
    #[error("Undefined function: {0}")]
    UndefinedFunc(String),
}

pub fn compile_to_object(program: &Program) -> Result<Vec<u8>, CodegenError> {
    compile_to_object_for_target(program, None)
}

pub fn compile_to_object_for_target(
    program: &Program,
    target_triple: Option<&str>,
) -> Result<Vec<u8>, CodegenError> {
    let mut flag_builder = settings::builder();
    flag_builder
        .set("opt_level", "speed")
        .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
    flag_builder
        .set("is_pic", "true")
        .map_err(|e| CodegenError::Cranelift(e.to_string()))?;

    let isa_builder = match target_triple {
        Some(t) => {
            let triple: target_lexicon::Triple = t
                .parse()
                .map_err(|e| CodegenError::Cranelift(format!("Invalid target triple '{t}': {e}")))?;
            cranelift_codegen::isa::lookup(triple)
                .map_err(|e| CodegenError::Cranelift(format!("Unsupported target '{t}': {e}")))?
        }
        None => cranelift_native::builder()
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?,
    };
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|e| CodegenError::Cranelift(e.to_string()))?;

    let obj_builder = ObjectBuilder::new(
        isa,
        "daku_module",
        cranelift_module::default_libcall_names(),
    )
    .map_err(|e| CodegenError::Cranelift(e.to_string()))?;

    let mut module = ObjectModule::new(obj_builder);
    let ptr_type = module.target_config().pointer_type();

    // Declare runtime externs
    let runtime = RuntimeFuncs {
        print_i64: declare_extern(&mut module, "daku_print_i64", &[types::I64], None)?,
        print_f64: declare_extern(&mut module, "daku_print_f64", &[types::F64], None)?,
        print_bool: declare_extern(&mut module, "daku_print_bool", &[types::I8], None)?,
        print_str: declare_extern(&mut module, "daku_print_str", &[ptr_type], None)?,
        print_val: declare_extern(&mut module, "daku_print_val", &[types::I64], None)?,
        time_ms: declare_extern(&mut module, "daku_time_ms", &[], Some(types::I64))?,
        sleep_ms: declare_extern(&mut module, "daku_sleep_ms", &[types::I64], None)?,
        json_stringify: declare_extern(
            &mut module,
            "daku_json_stringify",
            &[types::I64],
            Some(types::I64),
        )?,
        json_parse: declare_extern(
            &mut module,
            "daku_json_parse",
            &[ptr_type],
            Some(types::I64),
        )?,
        fs_write: declare_extern(
            &mut module,
            "daku_fs_write",
            &[ptr_type, ptr_type],
            Some(types::I8),
        )?,
        fs_read: declare_extern(&mut module, "daku_fs_read", &[ptr_type], Some(types::I64))?,
        http_serve: declare_extern(
            &mut module,
            "daku_http_serve",
            &[types::I64, ptr_type],
            None,
        )?,
        http_route: declare_extern(
            &mut module,
            "daku_http_route",
            &[ptr_type, ptr_type, ptr_type],
            None,
        )?,
        http_json: declare_extern(
            &mut module,
            "daku_http_json",
            &[ptr_type, types::I64],
            None,
        )?,
        http_static: declare_extern(
            &mut module,
            "daku_http_static",
            &[ptr_type, ptr_type],
            None,
        )?,
        http_cors: declare_extern(&mut module, "daku_http_cors", &[ptr_type], Some(types::I64))?,
        env_load: declare_extern(&mut module, "daku_env_load", &[ptr_type], Some(types::I64))?,
        env_get: declare_extern(&mut module, "daku_env_get", &[ptr_type], Some(types::I64))?,
        http_listen: declare_extern(&mut module, "daku_http_listen", &[types::I64], None)?,
        gpu_info: declare_extern(&mut module, "daku_gpu_info", &[], Some(types::I64))?,
        gpu_compute: declare_extern(
            &mut module,
            "daku_gpu_compute",
            &[types::I64],
            Some(types::I64),
        )?,
        tcp_serve: declare_extern(&mut module, "daku_tcp_serve", &[types::I64], None)?,
        udp_serve: declare_extern(&mut module, "daku_udp_serve", &[types::I64], None)?,
        ws_serve: declare_extern(&mut module, "daku_ws_serve", &[types::I64], None)?,
        kv_open: declare_extern(&mut module, "daku_kv_open", &[ptr_type], Some(types::I64))?,
        kv_set: declare_extern(
            &mut module,
            "daku_kv_set",
            &[types::I64, ptr_type, ptr_type],
            Some(types::I64),
        )?,
        kv_get: declare_extern(
            &mut module,
            "daku_kv_get",
            &[types::I64, ptr_type],
            Some(types::I64),
        )?,
        mongoose_connect: declare_extern(
            &mut module,
            "daku_mongoose_connect",
            &[ptr_type],
            Some(types::I64),
        )?,
        mongoose_create: declare_extern(
            &mut module,
            "daku_mongoose_create",
            &[ptr_type, ptr_type, types::I64],
            Some(types::I64),
        )?,
        mongoose_find_by_id: declare_extern(
            &mut module,
            "daku_mongoose_find_by_id",
            &[ptr_type, ptr_type],
            Some(types::I64),
        )?,
        mongoose_delete_by_id: declare_extern(
            &mut module,
            "daku_mongoose_delete_by_id",
            &[ptr_type, ptr_type],
            Some(types::I64),
        )?,
        box_i64: declare_extern(&mut module, "daku_box_i64", &[types::I64], Some(types::I64))?,
        unbox_i64: declare_extern(&mut module, "daku_unbox_i64", &[types::I64], Some(types::I64))?,
        box_f64: declare_extern(&mut module, "daku_box_f64", &[types::F64], Some(types::I64))?,
        box_bool: declare_extern(&mut module, "daku_box_bool", &[types::I8], Some(types::I64))?,
        box_str: declare_extern(&mut module, "daku_box_str", &[ptr_type], Some(types::I64))?,
        obj_new: declare_extern(&mut module, "daku_obj_new", &[], Some(types::I64))?,
        register_key: declare_extern(
            &mut module,
            "daku_register_key",
            &[types::I32, ptr_type],
            None,
        )?,
        obj_set_ic: declare_extern(
            &mut module,
            "daku_obj_set_ic",
            &[types::I64, types::I32, types::I64, ptr_type],
            None,
        )?,
        obj_get_ic: declare_extern(
            &mut module,
            "daku_obj_get_ic",
            &[types::I64, types::I32, ptr_type],
            Some(types::I64),
        )?,
        arr_new: declare_extern(&mut module, "daku_arr_new", &[], Some(types::I64))?,
        arr_push_i64: declare_extern(
            &mut module,
            "daku_arr_push_i64",
            &[types::I64, types::I64],
            Some(types::I64),
        )?,
        arr_push: declare_extern(
            &mut module,
            "daku_arr_push",
            &[types::I64, types::I64],
            Some(types::I64),
        )?,
        arr_get_i64: declare_extern(
            &mut module,
            "daku_arr_get_i64",
            &[types::I64, types::I64],
            Some(types::I64),
        )?,
        arr_get: declare_extern(
            &mut module,
            "daku_arr_get",
            &[types::I64, types::I64],
            Some(types::I64),
        )?,
        arr_set: declare_extern(
            &mut module,
            "daku_arr_set",
            &[types::I64, types::I64, types::I64],
            None,
        )?,
        arr_len: declare_extern(&mut module, "daku_arr_len", &[types::I64], Some(types::I64))?,
        arr_push_range: declare_extern(
            &mut module,
            "daku_arr_push_range",
            &[types::I64, types::I64, types::I64],
            None,
        )?,
        arr_sum_i64: declare_extern(
            &mut module,
            "daku_arr_sum_i64",
            &[types::I64],
            Some(types::I64),
        )?,
    };

    // Declare all user functions first (supports recursion & forward calls)
    let mut func_ids: HashMap<String, (FuncId, Type)> = HashMap::new();
    for f in &program.functions {
        let mut sig = module.make_signature();
        for p in &f.params {
            sig.params.push(AbiParam::new(cl_type(&p.ty, ptr_type)));
        }
        if f.return_type != Type::Void {
            sig.returns
                .push(AbiParam::new(cl_type(&f.return_type, ptr_type)));
        }
        let id = module
            .declare_function(&f.name, Linkage::Local, &sig)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        func_ids.insert(f.name.clone(), (id, f.return_type.clone()));
    }

    // Declare `daku_main` entry point
    let mut main_sig = module.make_signature();
    main_sig.returns.push(AbiParam::new(types::I32));
    let main_id = module
        .declare_function("daku_main", Linkage::Export, &main_sig)
        .map_err(|e| CodegenError::Cranelift(e.to_string()))?;

    let mut ctx = module.make_context();
    let mut fb_ctx = FunctionBuilderContext::new();
    let mut str_counter: usize = 0;
    let mut ic_counter: usize = 0;
    let mut prop_keys: HashMap<String, u32> = HashMap::new();

    // Compile each user function
    for f in &program.functions {
        ctx.func.signature = module
            .declarations()
            .get_function_decl(func_ids[&f.name].0)
            .signature
            .clone();
        {
            let mut builder = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
            let entry = builder.create_block();
            builder.append_block_params_for_function_params(entry);
            builder.switch_to_block(entry);
            builder.seal_block(entry);

            let mut compiler = FuncCompiler {
                module: &mut module,
                builder,
                vars: HashMap::new(),
                next_var: 0,
                func_ids: &func_ids,
                runtime,
                ptr_type,
                str_counter: &mut str_counter,
                ic_counter: &mut ic_counter,
                prop_keys: &mut prop_keys,
                return_type: f.return_type.clone(),
            };

            for (i, p) in f.params.iter().enumerate() {
                let val = compiler.builder.block_params(entry)[i];
                compiler.declare_var(&p.name, p.ty.clone(), val);
            }

            let mut terminated = false;
            for stmt in &f.body {
                if compiler.compile_stmt(stmt)? {
                    terminated = true;
                    break;
                }
            }

            if !terminated {
                match f.return_type {
                    Type::Void => {
                        compiler.builder.ins().return_(&[]);
                    }
                    Type::I64 | Type::Any => {
                        let z = compiler.builder.ins().iconst(types::I64, 0);
                        compiler.builder.ins().return_(&[z]);
                    }
                    Type::F64 => {
                        let z = compiler.builder.ins().f64const(0.0);
                        compiler.builder.ins().return_(&[z]);
                    }
                    Type::Bool => {
                        let z = compiler.builder.ins().iconst(types::I8, 0);
                        compiler.builder.ins().return_(&[z]);
                    }
                    Type::Str => {
                        let z = compiler.builder.ins().iconst(ptr_type, 0);
                        compiler.builder.ins().return_(&[z]);
                    }
                }
            }

            compiler.builder.finalize();
        }
        let id = func_ids[&f.name].0;
        module
            .define_function(id, &mut ctx)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        module.clear_context(&mut ctx);
    }

    // Compile `daku_main`
    ctx.func.signature = main_sig;
    {
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
        let entry = builder.create_block();
        builder.switch_to_block(entry);
        builder.seal_block(entry);

        let mut compiler = FuncCompiler {
            module: &mut module,
            builder,
            vars: HashMap::new(),
            next_var: 0,
            func_ids: &func_ids,
            runtime,
            ptr_type,
            str_counter: &mut str_counter,
            ic_counter: &mut ic_counter,
            prop_keys: &mut prop_keys,
            return_type: Type::Void,
        };

        for stmt in &program.top_level {
            if compiler.compile_stmt(stmt)? {
                break;
            }
        }

        let zero = compiler.builder.ins().iconst(types::I32, 0);
        compiler.builder.ins().return_(&[zero]);
        compiler.builder.finalize();
    }
    module
        .define_function(main_id, &mut ctx)
        .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
    module.clear_context(&mut ctx);

    let product = module.finish();
    product
        .emit()
        .map_err(|e| CodegenError::Cranelift(e.to_string()))
}

#[derive(Clone, Copy)]
struct RuntimeFuncs {
    print_i64: FuncId,
    print_f64: FuncId,
    print_bool: FuncId,
    print_str: FuncId,
    print_val: FuncId,
    time_ms: FuncId,
    sleep_ms: FuncId,
    json_stringify: FuncId,
    json_parse: FuncId,
    fs_write: FuncId,
    fs_read: FuncId,
    http_serve: FuncId,
    http_route: FuncId,
    http_json: FuncId,
    http_static: FuncId,
    http_cors: FuncId,
    env_load: FuncId,
    env_get: FuncId,
    http_listen: FuncId,
    gpu_info: FuncId,
    gpu_compute: FuncId,
    tcp_serve: FuncId,
    udp_serve: FuncId,
    ws_serve: FuncId,
    kv_open: FuncId,
    kv_set: FuncId,
    kv_get: FuncId,
    mongoose_connect: FuncId,
    mongoose_create: FuncId,
    mongoose_find_by_id: FuncId,
    mongoose_delete_by_id: FuncId,
    box_i64: FuncId,
    unbox_i64: FuncId,
    box_f64: FuncId,
    box_bool: FuncId,
    box_str: FuncId,
    obj_new: FuncId,
    register_key: FuncId,
    obj_set_ic: FuncId,
    obj_get_ic: FuncId,
    arr_new: FuncId,
    arr_push_i64: FuncId,
    arr_push: FuncId,
    arr_get_i64: FuncId,
    arr_get: FuncId,
    arr_set: FuncId,
    arr_len: FuncId,
    arr_push_range: FuncId,
    arr_sum_i64: FuncId,
}

fn declare_extern(
    module: &mut ObjectModule,
    name: &str,
    params: &[types::Type],
    ret: Option<types::Type>,
) -> Result<FuncId, CodegenError> {
    let mut sig = module.make_signature();
    for &p in params {
        sig.params.push(AbiParam::new(p));
    }
    if let Some(r) = ret {
        sig.returns.push(AbiParam::new(r));
    }
    module
        .declare_function(name, Linkage::Import, &sig)
        .map_err(|e| CodegenError::Cranelift(e.to_string()))
}

fn cl_type(ty: &Type, ptr_type: types::Type) -> types::Type {
    match ty {
        Type::I64 | Type::Any => types::I64,
        Type::F64 => types::F64,
        Type::Bool => types::I8,
        Type::Str => ptr_type,
        Type::Void => types::I64,
    }
}

struct FuncCompiler<'a, 'b> {
    module: &'a mut ObjectModule,
    builder: FunctionBuilder<'b>,
    vars: HashMap<String, (Variable, Type)>,
    next_var: u32,
    func_ids: &'a HashMap<String, (FuncId, Type)>,
    runtime: RuntimeFuncs,
    ptr_type: types::Type,
    str_counter: &'a mut usize,
    ic_counter: &'a mut usize,
    prop_keys: &'a mut HashMap<String, u32>,
    return_type: Type,
}

impl<'a, 'b> FuncCompiler<'a, 'b> {
    fn intern_key(&mut self, name: &str) -> Result<u32, CodegenError> {
        if let Some(&id) = self.prop_keys.get(name) {
            return Ok(id);
        }
        let id = self.prop_keys.len() as u32;
        self.prop_keys.insert(name.to_string(), id);
        let key_ptr = self.emit_cstr(name)?;
        let key_val = self.builder.ins().iconst(types::I32, id as i64);
        let f = self
            .module
            .declare_func_in_func(self.runtime.register_key, self.builder.func);
        self.builder.ins().call(f, &[key_val, key_ptr]);
        Ok(id)
    }

    fn emit_ic_slot(&mut self) -> Result<Value, CodegenError> {
        let ic_name = format!(".Lic_{}", *self.ic_counter);
        *self.ic_counter += 1;
        let mut desc = DataDescription::new();
        // shape_id = u32::MAX (uninitialized), slot_idx = 0
        desc.define(Box::new([0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]));
        let data_id = self
            .module
            .declare_data(&ic_name, Linkage::Local, true, false)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        self.module
            .define_data(data_id, &desc)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        let gv = self.module.declare_data_in_func(data_id, self.builder.func);
        Ok(self.builder.ins().symbol_value(self.ptr_type, gv))
    }
    fn declare_var(&mut self, name: &str, ty: Type, val: Value) {
        let var = Variable::from_u32(self.next_var);
        self.next_var += 1;
        self.builder.declare_var(var, cl_type(&ty, self.ptr_type));
        self.builder.def_var(var, val);
        self.vars.insert(name.to_string(), (var, ty));
    }

    fn emit_cstr(&mut self, s: &str) -> Result<Value, CodegenError> {
        let data_name = format!(".Lstr_{}", *self.str_counter);
        *self.str_counter += 1;
        let mut bytes = s.as_bytes().to_vec();
        bytes.push(0);
        let mut desc = DataDescription::new();
        desc.define(bytes.into_boxed_slice());
        let data_id = self
            .module
            .declare_data(&data_name, Linkage::Local, false, false)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        self.module
            .define_data(data_id, &desc)
            .map_err(|e| CodegenError::Cranelift(e.to_string()))?;
        let gv = self.module.declare_data_in_func(data_id, self.builder.func);
        Ok(self.builder.ins().symbol_value(self.ptr_type, gv))
    }

    fn box_value(&mut self, val: Value, ty: &Type) -> Value {
        match ty {
            Type::Any => val,
            Type::I64 => {
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.box_i64, self.builder.func);
                let c = self.builder.ins().call(f, &[val]);
                self.builder.inst_results(c)[0]
            }
            Type::F64 => {
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.box_f64, self.builder.func);
                let c = self.builder.ins().call(f, &[val]);
                self.builder.inst_results(c)[0]
            }
            Type::Bool => {
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.box_bool, self.builder.func);
                let c = self.builder.ins().call(f, &[val]);
                self.builder.inst_results(c)[0]
            }
            Type::Str => {
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.box_str, self.builder.func);
                let c = self.builder.ins().call(f, &[val]);
                self.builder.inst_results(c)[0]
            }
            Type::Void => self.builder.ins().iconst(types::I64, 0),
        }
    }

    fn unbox_i64(&mut self, val: Value, ty: &Type) -> Value {
        if *ty == Type::Any {
            let f = self
                .module
                .declare_func_in_func(self.runtime.unbox_i64, self.builder.func);
            let c = self.builder.ins().call(f, &[val]);
            self.builder.inst_results(c)[0]
        } else {
            val
        }
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<bool, CodegenError> {
        match stmt {
            Stmt::VarDecl { name, ty, init, .. } => {
                let (val, inferred) = self.compile_expr(init)?;
                let final_ty = ty.clone().unwrap_or(inferred);
                self.declare_var(name, final_ty, val);
                Ok(false)
            }
            Stmt::Assign { name, value } => {
                let (val, val_ty) = self.compile_expr(value)?;
                let (var, var_ty) = self
                    .vars
                    .get(name)
                    .cloned()
                    .ok_or_else(|| CodegenError::UndefinedVar(name.clone()))?;
                let coerced = if var_ty == Type::I64 && val_ty == Type::Any {
                    self.unbox_i64(val, &val_ty)
                } else if var_ty == Type::Any && val_ty != Type::Any {
                    self.box_value(val, &val_ty)
                } else {
                    val
                };
                self.builder.def_var(var, coerced);
                Ok(false)
            }
            Stmt::MemberSet { obj, prop, value } => {
                let (obj_val, _) = self.compile_expr(obj)?;
                let (val, val_ty) = self.compile_expr(value)?;
                let boxed = self.box_value(val, &val_ty);
                let key_id = self.intern_key(prop)?;
                let key_val = self.builder.ins().iconst(types::I32, key_id as i64);
                let ic_ptr = self.emit_ic_slot()?;
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.obj_set_ic, self.builder.func);
                self.builder
                    .ins()
                    .call(f, &[obj_val, key_val, boxed, ic_ptr]);
                Ok(false)
            }
            Stmt::IndexSet { arr, index, value } => {
                let (arr_val, _) = self.compile_expr(arr)?;
                let (idx_val, idx_ty) = self.compile_expr(index)?;
                let idx_i64 = self.unbox_i64(idx_val, &idx_ty);
                let (val, val_ty) = self.compile_expr(value)?;
                let boxed = self.box_value(val, &val_ty);
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.arr_set, self.builder.func);
                self.builder.ins().call(f, &[arr_val, idx_i64, boxed]);
                Ok(false)
            }
            Stmt::Expr(expr) => {
                self.compile_expr(expr)?;
                Ok(false)
            }
            Stmt::Return(expr) => {
                match expr {
                    Some(e) => {
                        let (val, _) = self.compile_expr(e)?;
                        self.builder.ins().return_(&[val]);
                    }
                    None => {
                        if self.return_type == Type::Void {
                            self.builder.ins().return_(&[]);
                        } else {
                            let z = self.builder.ins().iconst(types::I64, 0);
                            self.builder.ins().return_(&[z]);
                        }
                    }
                }
                Ok(true)
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let (cond_val, _) = self.compile_expr(cond)?;
                let then_block = self.builder.create_block();
                let else_block = self.builder.create_block();
                let merge_block = self.builder.create_block();

                self.builder
                    .ins()
                    .brif(cond_val, then_block, &[], else_block, &[]);

                self.builder.switch_to_block(then_block);
                self.builder.seal_block(then_block);
                let mut then_term = false;
                for s in then_body {
                    if self.compile_stmt(s)? {
                        then_term = true;
                        break;
                    }
                }
                if !then_term {
                    self.builder.ins().jump(merge_block, &[]);
                }

                self.builder.switch_to_block(else_block);
                self.builder.seal_block(else_block);
                let mut else_term = false;
                for s in else_body {
                    if self.compile_stmt(s)? {
                        else_term = true;
                        break;
                    }
                }
                if !else_term {
                    self.builder.ins().jump(merge_block, &[]);
                }

                self.builder.switch_to_block(merge_block);
                self.builder.seal_block(merge_block);
                Ok(then_term && else_term)
            }
            Stmt::While { cond, body } => {
                let header_block = self.builder.create_block();
                let body_block = self.builder.create_block();
                let exit_block = self.builder.create_block();

                self.builder.ins().jump(header_block, &[]);
                self.builder.switch_to_block(header_block);

                let (cond_val, _) = self.compile_expr(cond)?;
                self.builder
                    .ins()
                    .brif(cond_val, body_block, &[], exit_block, &[]);

                self.builder.switch_to_block(body_block);
                self.builder.seal_block(body_block);
                let mut body_term = false;
                for s in body {
                    if self.compile_stmt(s)? {
                        body_term = true;
                        break;
                    }
                }
                if !body_term {
                    self.builder.ins().jump(header_block, &[]);
                }

                self.builder.seal_block(header_block);
                self.builder.switch_to_block(exit_block);
                self.builder.seal_block(exit_block);
                Ok(false)
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(Value, Type), CodegenError> {
        match expr {
            Expr::Int(v) => Ok((self.builder.ins().iconst(types::I64, *v), Type::I64)),
            Expr::Float(v) => Ok((self.builder.ins().f64const(*v), Type::F64)),
            Expr::Bool(b) => Ok((
                self.builder
                    .ins()
                    .iconst(types::I8, if *b { 1 } else { 0 }),
                Type::Bool,
            )),
            Expr::Str(s) => Ok((self.emit_cstr(s)?, Type::Str)),
            Expr::Var(name) => {
                let &(var, ref ty) = self
                    .vars
                    .get(name)
                    .ok_or_else(|| CodegenError::UndefinedVar(name.clone()))?;
                let ty = ty.clone();
                Ok((self.builder.use_var(var), ty))
            }
            Expr::ObjectLiteral(props) => {
                let f_new = self
                    .module
                    .declare_func_in_func(self.runtime.obj_new, self.builder.func);
                let call = self.builder.ins().call(f_new, &[]);
                let obj_val = self.builder.inst_results(call)[0];
                for (k, v_expr) in props {
                    let (v, v_ty) = self.compile_expr(v_expr)?;
                    let boxed = self.box_value(v, &v_ty);
                    let key_id = self.intern_key(k)?;
                    let key_val = self.builder.ins().iconst(types::I32, key_id as i64);
                    let ic_ptr = self.emit_ic_slot()?;
                    let f_set = self
                        .module
                        .declare_func_in_func(self.runtime.obj_set_ic, self.builder.func);
                    self.builder
                        .ins()
                        .call(f_set, &[obj_val, key_val, boxed, ic_ptr]);
                }
                Ok((obj_val, Type::Any))
            }
            Expr::ArrayLiteral(elems) => {
                let f_new = self
                    .module
                    .declare_func_in_func(self.runtime.arr_new, self.builder.func);
                let call = self.builder.ins().call(f_new, &[]);
                let arr_val = self.builder.inst_results(call)[0];
                for el in elems {
                    let (v, v_ty) = self.compile_expr(el)?;
                    let boxed = self.box_value(v, &v_ty);
                    let f_push = self
                        .module
                        .declare_func_in_func(self.runtime.arr_push, self.builder.func);
                    self.builder.ins().call(f_push, &[arr_val, boxed]);
                }
                Ok((arr_val, Type::Any))
            }
            Expr::MemberGet { obj, prop } => {
                let (obj_val, _) = self.compile_expr(obj)?;
                if prop == "length" {
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.arr_len, self.builder.func);
                    let c = self.builder.ins().call(f, &[obj_val]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }
                let key_id = self.intern_key(prop)?;
                let key_val = self.builder.ins().iconst(types::I32, key_id as i64);
                let ic_ptr = self.emit_ic_slot()?;
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.obj_get_ic, self.builder.func);
                let c = self.builder.ins().call(f, &[obj_val, key_val, ic_ptr]);
                Ok((self.builder.inst_results(c)[0], Type::Any))
            }
            Expr::IndexGet { arr, index } => {
                let (arr_val, _) = self.compile_expr(arr)?;
                let (idx_val, idx_ty) = self.compile_expr(index)?;
                let idx_i64 = self.unbox_i64(idx_val, &idx_ty);
                let f = self
                    .module
                    .declare_func_in_func(self.runtime.arr_get, self.builder.func);
                let c = self.builder.ins().call(f, &[arr_val, idx_i64]);
                Ok((self.builder.inst_results(c)[0], Type::Any))
            }
            Expr::MethodCall { obj, method, args } => {
                let (obj_val, _) = self.compile_expr(obj)?;
                if method == "push" && args.len() == 1 {
                    let (v, v_ty) = self.compile_expr(&args[0])?;
                    if v_ty == Type::I64 {
                        let f = self
                            .module
                            .declare_func_in_func(self.runtime.arr_push_i64, self.builder.func);
                        let c = self.builder.ins().call(f, &[obj_val, v]);
                        return Ok((self.builder.inst_results(c)[0], Type::I64));
                    }
                    let boxed = self.box_value(v, &v_ty);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.arr_push, self.builder.func);
                    let c = self.builder.ins().call(f, &[obj_val, boxed]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }
                Err(CodegenError::UndefinedFunc(format!("method .{method}")))
            }
            Expr::Unary { op, expr } => {
                let (val, ty) = self.compile_expr(expr)?;
                match (op, &ty) {
                    (UnaryOp::Neg, Type::I64) => Ok((self.builder.ins().ineg(val), Type::I64)),
                    (UnaryOp::Neg, Type::F64) => Ok((self.builder.ins().fneg(val), Type::F64)),
                    (UnaryOp::Not, Type::Bool) => {
                        let one = self.builder.ins().iconst(types::I8, 1);
                        Ok((self.builder.ins().bxor(val, one), Type::Bool))
                    }
                    _ => Err(CodegenError::Cranelift("invalid unary op".into())),
                }
            }
            Expr::Binary { op, left, right } => {
                let (lv_raw, lt) = self.compile_expr(left)?;
                let (rv_raw, rt) = self.compile_expr(right)?;
                let lv = self.unbox_i64(lv_raw, &lt);
                let rv = self.unbox_i64(rv_raw, &rt);
                if lt == Type::F64 {
                    let res = match op {
                        BinOp::Add => (self.builder.ins().fadd(lv_raw, rv_raw), Type::F64),
                        BinOp::Sub => (self.builder.ins().fsub(lv_raw, rv_raw), Type::F64),
                        BinOp::Mul => (self.builder.ins().fmul(lv_raw, rv_raw), Type::F64),
                        BinOp::Div => (self.builder.ins().fdiv(lv_raw, rv_raw), Type::F64),
                        BinOp::Eq => (
                            self.builder.ins().fcmp(FloatCC::Equal, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        BinOp::Neq => (
                            self.builder.ins().fcmp(FloatCC::NotEqual, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        BinOp::Lt => (
                            self.builder.ins().fcmp(FloatCC::LessThan, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        BinOp::Lte => (
                            self.builder
                                .ins()
                                .fcmp(FloatCC::LessThanOrEqual, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        BinOp::Gt => (
                            self.builder
                                .ins()
                                .fcmp(FloatCC::GreaterThan, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        BinOp::Gte => (
                            self.builder
                                .ins()
                                .fcmp(FloatCC::GreaterThanOrEqual, lv_raw, rv_raw),
                            Type::Bool,
                        ),
                        _ => return Err(CodegenError::Cranelift("unsupported float op".into())),
                    };
                    return Ok(res);
                }

                let res = match op {
                    BinOp::Add => (self.builder.ins().iadd(lv, rv), Type::I64),
                    BinOp::Sub => (self.builder.ins().isub(lv, rv), Type::I64),
                    BinOp::Mul => (self.builder.ins().imul(lv, rv), Type::I64),
                    BinOp::Div => (self.builder.ins().sdiv(lv, rv), Type::I64),
                    BinOp::Mod => (self.builder.ins().srem(lv, rv), Type::I64),
                    BinOp::Eq => (self.builder.ins().icmp(IntCC::Equal, lv, rv), Type::Bool),
                    BinOp::Neq => (
                        self.builder.ins().icmp(IntCC::NotEqual, lv, rv),
                        Type::Bool,
                    ),
                    BinOp::Lt => (
                        self.builder.ins().icmp(IntCC::SignedLessThan, lv, rv),
                        Type::Bool,
                    ),
                    BinOp::Lte => (
                        self.builder
                            .ins()
                            .icmp(IntCC::SignedLessThanOrEqual, lv, rv),
                        Type::Bool,
                    ),
                    BinOp::Gt => (
                        self.builder.ins().icmp(IntCC::SignedGreaterThan, lv, rv),
                        Type::Bool,
                    ),
                    BinOp::Gte => (
                        self.builder
                            .ins()
                            .icmp(IntCC::SignedGreaterThanOrEqual, lv, rv),
                        Type::Bool,
                    ),
                    BinOp::And => (self.builder.ins().band(lv, rv), Type::Bool),
                    BinOp::Or => (self.builder.ins().bor(lv, rv), Type::Bool),
                };
                Ok(res)
            }
            Expr::Call { callee, args } => {
                if callee == "console.log" || callee == "print" {
                    for arg in args {
                        let (val, ty) = self.compile_expr(arg)?;
                        let rt_id = match ty {
                            Type::I64 => self.runtime.print_i64,
                            Type::F64 => self.runtime.print_f64,
                            Type::Bool => self.runtime.print_bool,
                            Type::Str => self.runtime.print_str,
                            Type::Any => self.runtime.print_val,
                            Type::Void => continue,
                        };
                        let func_ref = self.module.declare_func_in_func(rt_id, self.builder.func);
                        self.builder.ins().call(func_ref, &[val]);
                    }
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.serve" || callee == "http.serve") && args.len() == 2 {
                    let (port_v, port_t) = self.compile_expr(&args[0])?;
                    let port_i64 = self.unbox_i64(port_v, &port_t);
                    let (body_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_serve, self.builder.func);
                    self.builder.ins().call(f, &[port_i64, body_v]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.get" || callee == "http.get") && args.len() == 2 {
                    let method_ptr = self.emit_cstr("GET")?;
                    let (path_v, _) = self.compile_expr(&args[0])?;
                    let (body_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_route, self.builder.func);
                    self.builder.ins().call(f, &[method_ptr, path_v, body_v]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.post" || callee == "http.post") && args.len() == 2 {
                    let method_ptr = self.emit_cstr("POST")?;
                    let (path_v, _) = self.compile_expr(&args[0])?;
                    let (body_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_route, self.builder.func);
                    self.builder.ins().call(f, &[method_ptr, path_v, body_v]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.json" || callee == "http.json") && args.len() == 2 {
                    let (path_v, _) = self.compile_expr(&args[0])?;
                    let (val, val_ty) = self.compile_expr(&args[1])?;
                    let boxed = self.box_value(val, &val_ty);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_json, self.builder.func);
                    self.builder.ins().call(f, &[path_v, boxed]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.staticRoute" || callee == "http.static") && args.len() == 2 {
                    let (path_v, _) = self.compile_expr(&args[0])?;
                    let (body_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_static, self.builder.func);
                    self.builder.ins().call(f, &[path_v, body_v]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if (callee == "Daku.cors" || callee == "http.cors") && args.len() == 1 {
                    let (origin_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_cors, self.builder.func);
                    let c = self.builder.ins().call(f, &[origin_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Daku.envLoad" && args.len() == 1 {
                    let (p_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.env_load, self.builder.func);
                    let c = self.builder.ins().call(f, &[p_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Daku.envGet" && args.len() == 1 {
                    let (k_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.env_get, self.builder.func);
                    let c = self.builder.ins().call(f, &[k_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if (callee == "Daku.listen" || callee == "http.listen") && args.len() == 1 {
                    let (port_v, port_t) = self.compile_expr(&args[0])?;
                    let port_i64 = self.unbox_i64(port_v, &port_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.http_listen, self.builder.func);
                    self.builder.ins().call(f, &[port_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "Daku.gpuInfo" && args.is_empty() {
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.gpu_info, self.builder.func);
                    let c = self.builder.ins().call(f, &[]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if callee == "Daku.gpuCompute" && args.len() == 1 {
                    let (n_v, n_t) = self.compile_expr(&args[0])?;
                    let n_i64 = self.unbox_i64(n_v, &n_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.gpu_compute, self.builder.func);
                    let c = self.builder.ins().call(f, &[n_i64]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Daku.tcpServe" && args.len() == 1 {
                    let (p_v, p_t) = self.compile_expr(&args[0])?;
                    let p_i64 = self.unbox_i64(p_v, &p_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.tcp_serve, self.builder.func);
                    self.builder.ins().call(f, &[p_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "Daku.udpServe" && args.len() == 1 {
                    let (p_v, p_t) = self.compile_expr(&args[0])?;
                    let p_i64 = self.unbox_i64(p_v, &p_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.udp_serve, self.builder.func);
                    self.builder.ins().call(f, &[p_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "Daku.wsServe" && args.len() == 1 {
                    let (p_v, p_t) = self.compile_expr(&args[0])?;
                    let p_i64 = self.unbox_i64(p_v, &p_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.ws_serve, self.builder.func);
                    self.builder.ins().call(f, &[p_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "Daku.kvOpen" && args.len() == 1 {
                    let (p_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.kv_open, self.builder.func);
                    let c = self.builder.ins().call(f, &[p_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Daku.kvSet" && args.len() == 3 {
                    let (h_v, h_t) = self.compile_expr(&args[0])?;
                    let h_i64 = self.unbox_i64(h_v, &h_t);
                    let (k_v, _) = self.compile_expr(&args[1])?;
                    let (v_v, _) = self.compile_expr(&args[2])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.kv_set, self.builder.func);
                    let c = self.builder.ins().call(f, &[h_i64, k_v, v_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Daku.kvGet" && args.len() == 2 {
                    let (h_v, h_t) = self.compile_expr(&args[0])?;
                    let h_i64 = self.unbox_i64(h_v, &h_t);
                    let (k_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.kv_get, self.builder.func);
                    let c = self.builder.ins().call(f, &[h_i64, k_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if callee == "mongoose.connect" && args.len() == 1 {
                    let (u_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.mongoose_connect, self.builder.func);
                    let c = self.builder.ins().call(f, &[u_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "mongoose.create" && args.len() == 3 {
                    let (col_v, _) = self.compile_expr(&args[0])?;
                    let (id_v, _) = self.compile_expr(&args[1])?;
                    let (doc_v, doc_t) = self.compile_expr(&args[2])?;
                    let boxed = self.box_value(doc_v, &doc_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.mongoose_create, self.builder.func);
                    let c = self.builder.ins().call(f, &[col_v, id_v, boxed]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "mongoose.findById" && args.len() == 2 {
                    let (col_v, _) = self.compile_expr(&args[0])?;
                    let (id_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.mongoose_find_by_id, self.builder.func);
                    let c = self.builder.ins().call(f, &[col_v, id_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if callee == "mongoose.deleteById" && args.len() == 2 {
                    let (col_v, _) = self.compile_expr(&args[0])?;
                    let (id_v, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.mongoose_delete_by_id, self.builder.func);
                    let c = self.builder.ins().call(f, &[col_v, id_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::I64));
                }

                if callee == "Date.now" {
                    let func_ref = self
                        .module
                        .declare_func_in_func(self.runtime.time_ms, self.builder.func);
                    let call = self.builder.ins().call(func_ref, &[]);
                    let val = self.builder.inst_results(call)[0];
                    return Ok((val, Type::I64));
                }

                if callee == "Promise.resolve" && args.len() == 1 {
                    // Zero-cost async elision: resolves directly in registers!
                    return self.compile_expr(&args[0]);
                }

                if callee == "sleep" && args.len() == 1 {
                    let (ms, ms_t) = self.compile_expr(&args[0])?;
                    let ms_i64 = self.unbox_i64(ms, &ms_t);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.sleep_ms, self.builder.func);
                    self.builder.ins().call(f, &[ms_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "Math.abs" && args.len() == 1 {
                    let (v, ty) = self.compile_expr(&args[0])?;
                    if ty == Type::F64 {
                        return Ok((self.builder.ins().fabs(v), Type::F64));
                    }
                    let vi = self.unbox_i64(v, &ty);
                    return Ok((self.builder.ins().iabs(vi), Type::I64));
                }

                if callee == "Math.max" && args.len() == 2 {
                    let (a, at) = self.compile_expr(&args[0])?;
                    let (b, bt) = self.compile_expr(&args[1])?;
                    let ai = self.unbox_i64(a, &at);
                    let bi = self.unbox_i64(b, &bt);
                    return Ok((self.builder.ins().smax(ai, bi), Type::I64));
                }

                if callee == "Math.min" && args.len() == 2 {
                    let (a, at) = self.compile_expr(&args[0])?;
                    let (b, bt) = self.compile_expr(&args[1])?;
                    let ai = self.unbox_i64(a, &at);
                    let bi = self.unbox_i64(b, &bt);
                    return Ok((self.builder.ins().smin(ai, bi), Type::I64));
                }

                if callee == "Math.sqrt" && args.len() == 1 {
                    let (v, ty) = self.compile_expr(&args[0])?;
                    let vf = if ty == Type::F64 {
                        v
                    } else {
                        let vi = self.unbox_i64(v, &ty);
                        self.builder.ins().fcvt_from_sint(types::F64, vi)
                    };
                    return Ok((self.builder.ins().sqrt(vf), Type::F64));
                }

                if callee == "JSON.stringify" && args.len() == 1 {
                    let (v, ty) = self.compile_expr(&args[0])?;
                    let boxed = self.box_value(v, &ty);
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.json_stringify, self.builder.func);
                    let c = self.builder.ins().call(f, &[boxed]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if callee == "JSON.parse" && args.len() == 1 {
                    let (s_v, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.json_parse, self.builder.func);
                    let c = self.builder.ins().call(f, &[s_v]);
                    return Ok((self.builder.inst_results(c)[0], Type::Any));
                }

                if callee == "fs.writeFileSync" && args.len() == 2 {
                    let (p, _) = self.compile_expr(&args[0])?;
                    let (c, _) = self.compile_expr(&args[1])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.fs_write, self.builder.func);
                    let call = self.builder.ins().call(f, &[p, c]);
                    return Ok((self.builder.inst_results(call)[0], Type::Bool));
                }

                if callee == "fs.readFileSync" && args.len() == 1 {
                    let (p, _) = self.compile_expr(&args[0])?;
                    let f = self
                        .module
                        .declare_func_in_func(self.runtime.fs_read, self.builder.func);
                    let call = self.builder.ins().call(f, &[p]);
                    return Ok((self.builder.inst_results(call)[0], Type::Any));
                }

                if callee == "__daku_arr_push_range" && args.len() == 3 {
                    let (arr_v, _) = self.compile_expr(&args[0])?;
                    let (s_v, s_t) = self.compile_expr(&args[1])?;
                    let (e_v, e_t) = self.compile_expr(&args[2])?;
                    let s_i64 = self.unbox_i64(s_v, &s_t);
                    let e_i64 = self.unbox_i64(e_v, &e_t);
                    let func_ref = self
                        .module
                        .declare_func_in_func(self.runtime.arr_push_range, self.builder.func);
                    self.builder.ins().call(func_ref, &[arr_v, s_i64, e_i64]);
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    return Ok((zero, Type::Void));
                }

                if callee == "__daku_arr_sum_i64" && args.len() == 1 {
                    let (arr_v, _) = self.compile_expr(&args[0])?;
                    let func_ref = self
                        .module
                        .declare_func_in_func(self.runtime.arr_sum_i64, self.builder.func);
                    let call = self.builder.ins().call(func_ref, &[arr_v]);
                    let val = self.builder.inst_results(call)[0];
                    return Ok((val, Type::I64));
                }

                if callee == "__daku_arr_get_i64" && args.len() == 2 {
                    let (arr_v, _) = self.compile_expr(&args[0])?;
                    let (idx_v, idx_t) = self.compile_expr(&args[1])?;
                    let idx_i64 = self.unbox_i64(idx_v, &idx_t);
                    let func_ref = self
                        .module
                        .declare_func_in_func(self.runtime.arr_get_i64, self.builder.func);
                    let call = self.builder.ins().call(func_ref, &[arr_v, idx_i64]);
                    let val = self.builder.inst_results(call)[0];
                    return Ok((val, Type::I64));
                }

                let (func_id, ret_ty) = self
                    .func_ids
                    .get(callee)
                    .cloned()
                    .ok_or_else(|| CodegenError::UndefinedFunc(callee.clone()))?;

                let mut arg_vals = Vec::with_capacity(args.len());
                for arg in args {
                    let (v, _) = self.compile_expr(arg)?;
                    arg_vals.push(v);
                }

                let func_ref = self
                    .module
                    .declare_func_in_func(func_id, self.builder.func);
                let call = self.builder.ins().call(func_ref, &arg_vals);
                if ret_ty == Type::Void {
                    let zero = self.builder.ins().iconst(types::I64, 0);
                    Ok((zero, Type::Void))
                } else {
                    let val = self.builder.inst_results(call)[0];
                    Ok((val, ret_ty))
                }
            }
            Expr::ArrowFunction { .. } => Err(CodegenError::Cranelift(
                "un-lifted arrow function in codegen".into(),
            )),
        }
    }
}
