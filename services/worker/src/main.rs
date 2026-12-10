#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let _jobs = edupay_reconciliation::JobKind::LedgerReconciliation;
    tracing::info!("EduPay Africa Stellar worker foundation started; no payment jobs are enabled");
    tokio::signal::ctrl_c()
        .await
        .expect("worker must receive shutdown signal");
}
