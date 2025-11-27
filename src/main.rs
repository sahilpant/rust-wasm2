use anyhow::{Ok, Result};
use wasmtime::{Engine, Store, component::{Component, Linker,TypedFunc}};
use wasmtime_wasi::{ResourceTable, WasiCtx, WasiCtxView, WasiView};


struct HostState {
    ctx: WasiCtx,
    table: ResourceTable,
}
impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.ctx, table: &mut self.table }
    }
}

fn main() -> Result<()> {
    let engine = Engine::default();
    
    let mut linker:Linker<HostState> = Linker::new(&engine);

    wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;

    let wasi = WasiCtx::builder().inherit_stdio().build();

    let mut store = Store::new(
        &engine,
        HostState {
            ctx: wasi,
            table: ResourceTable::new(),
        },
    );

    let module = Component::from_file(&engine, "target/wasm32-wasip2/release/wasi_binary.wasm")?;

    let instance = linker.instantiate(&mut store, &module)?;

    let evaluate: TypedFunc<(i32,i32), (i32,)> = instance.get_typed_func(&mut store, "evaluate")?;

    let amount = 12_000;
    let risk_score = 40;

    let decision_code = evaluate.call(&mut store, (amount,risk_score))?;

    let decision = match decision_code.0 {
        0 => "REJECT",
        1 => "APPROVE",
        other => {
            eprint!("unexpected decision code from WASM:{other}");
            "ERROR"
        }
    };

    println!(
        "Amount={amount}, Risk={risk_score} → decision={decision}"
    );
    
    Ok(())
}
