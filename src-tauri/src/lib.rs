pub mod core;
pub mod infra;
pub mod modules;

use tauri::Manager;

use crate::core::db::open_sqlite_pool;
use crate::core::paths::DataPaths;
use crate::core::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_local_data_dir()
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let paths = DataPaths::from_root(app_data_dir)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let pool = tauri::async_runtime::block_on(open_sqlite_pool(&paths.db_file))
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

            app.manage(AppState::new(paths, pool));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            modules::accounts::commands::list_accounts,
            modules::accounts::commands::create_account,
            modules::accounts::commands::update_account,
            modules::accounts::commands::set_account_archived,
            modules::accounts::commands::adjust_account_balance,
            modules::settings::commands::get_settings,
            modules::settings::commands::update_settings,
            infra::backup::list_backups_cmd,
            infra::backup::create_backup_cmd,
            infra::backup::restore_backup_cmd,
            modules::finance::commands::list_categories,
            modules::finance::commands::create_category,
            modules::finance::commands::update_category,
            modules::finance::commands::set_category_archived,
            modules::finance::commands::record_transaction,
            modules::finance::commands::record_refund,
            modules::finance::commands::reverse_entry,
            modules::finance::commands::list_journal_entries,
            modules::finance::commands::get_monthly_finance_summary,
            modules::budgets::commands::list_budgets,
            modules::budgets::commands::upsert_budget,
            modules::budgets::commands::delete_budget,
            modules::imports::commands::preview_import_bytes,
            modules::imports::commands::commit_import_rows,
            modules::imports::commands::export_ledger_csv,
            modules::imports::commands::export_ledger_json,
            modules::tasks::commands::list_tasks,
            modules::tasks::commands::create_task,
            modules::tasks::commands::update_task,
            modules::tasks::commands::toggle_task_complete,
            modules::tasks::commands::set_task_archived,
            modules::tasks::commands::compensate_due_reminders,
            modules::tasks::commands::dismiss_reminder,
            modules::tasks::commands::list_calendar_items,
            modules::cards::commands::list_credit_cards,
            modules::cards::commands::create_credit_card,
            modules::cards::commands::list_card_statements,
            modules::cards::commands::upsert_card_statement,
            modules::cards::commands::record_card_repayment,
            modules::cards::commands::preview_ccb_pdf_statement,
            modules::cards::commands::commit_parsed_statement,
            modules::investments::commands::list_instruments,
            modules::investments::commands::create_instrument,
            modules::investments::commands::record_investment_trade,
            modules::investments::commands::upsert_quote,
            modules::investments::commands::list_holdings,
            modules::investments::commands::list_investment_plans,
            modules::investments::commands::create_investment_plan,
            modules::assets::commands::list_assets,
            modules::assets::commands::create_asset,
            modules::assets::commands::record_asset_valuation,
            modules::assets::commands::upsert_exchange_rate,
            modules::assets::commands::list_exchange_rates,
            modules::assets::commands::generate_net_worth_snapshot,
            modules::assets::commands::list_net_worth_snapshots,
            modules::loans::commands::list_loans,
            modules::loans::commands::create_loan,
            modules::loans::commands::record_loan_payment,
            modules::loans::commands::list_loan_payments,
            modules::loans::commands::simulate_loan,
            modules::housing::commands::list_housing_events,
            modules::housing::commands::record_housing_event,
            modules::housing::commands::get_housing_summary,
            modules::subscriptions::commands::list_subscriptions,
            modules::subscriptions::commands::create_subscription,
            modules::subscriptions::commands::set_subscription_active,
            modules::subscriptions::commands::compensate_subscription_reminders,
            modules::tax::commands::list_tax_records,
            modules::tax::commands::create_tax_record,
            modules::tax::commands::simulate_annual_tax,
            modules::vehicles::commands::list_vehicles,
            modules::vehicles::commands::create_vehicle,
            modules::vehicles::commands::list_vehicle_events,
            modules::vehicles::commands::record_vehicle_event,
            modules::health::commands::list_health_metrics,
            modules::health::commands::create_health_metric,
            modules::health::commands::list_health_records,
            modules::health::commands::record_health,
            modules::health::commands::export_health_csv,
            modules::health::commands::export_health_json,
            modules::automation::commands::get_automation_status,
            modules::automation::commands::set_network_enabled,
            modules::automation::commands::trigger_quote_sync,
            modules::ai::commands::generate_readonly_report,
            modules::ai::commands::authorize_ai_write,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
