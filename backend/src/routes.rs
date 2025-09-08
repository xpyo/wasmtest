use axum::{extract::State, Json};
use serde::Deserialize;
use libsql::Database;
use wasmedge_sdk::{Vm, config::ConfigBuilder};

#[derive(Deserialize)]
pub struct ExecRequest {
    command: String,
}

pub async fn exec(
    State(_db): State<Database>,
    Json(payload): Json<ExecRequest>,
) -> String {
    // For now, ignore `payload.command` and run hello.wasm
    let config = ConfigBuilder::new().build().unwrap();
    let mut vm = Vm::new(Some(config)).unwrap();
    vm.run_wasm_file("hello.wasm", []).unwrap();
    format!("Executed WASM with command: {}", payload.command)
}
