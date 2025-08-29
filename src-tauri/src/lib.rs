// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use serde::{Serialize, Deserialize};
use once_cell::sync::Lazy;
use rusqlite::{Connection, params};
use std::sync::atomic::{AtomicBool, Ordering};
use keyring::Entry;

use std::sync::Mutex;

static DB: Lazy<Mutex<Connection>> = Lazy::new(|| {
    // Use temp directory to avoid file watcher issues in development
    let db_path = if cfg!(debug_assertions) {
        std::env::temp_dir().join("trading_app_dev.sqlite")
    } else {
        std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")).join("trading_app.sqlite")
    };
    let conn = Connection::open(db_path).expect("open db");
    init_db(&conn).expect("init db");
    Mutex::new(conn)
});

fn init_db(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode=DELETE;
        CREATE TABLE IF NOT EXISTS strategies(
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            enabled INTEGER NOT NULL,
            params TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS alerts(
            id TEXT PRIMARY KEY,
            strategy_id TEXT,
            symbol TEXT,
            side TEXT,
            strength REAL,
            reason TEXT,
            meta TEXT,
            created_at INTEGER NOT NULL,
            dedupe_key TEXT,
            acknowledged INTEGER DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS backtests(
            id TEXT PRIMARY KEY,
            strategy_id TEXT,
            params TEXT,
            start INTEGER,
            end INTEGER,
            timeframe TEXT,
            metrics TEXT,
            created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS backtest_trades(
            id TEXT PRIMARY KEY,
            backtest_id TEXT,
            symbol TEXT,
            entry_ts INTEGER,
            exit_ts INTEGER,
            entry_px REAL,
            exit_px REAL,
            pnl REAL,
            notes TEXT
        );
        CREATE TABLE IF NOT EXISTS settings(
            id TEXT PRIMARY KEY,
            json TEXT NOT NULL
        );
        "#
    )
}

#[tauri::command]
fn notify(title: &str, body: &str) -> Result<(), String> {
    // Temporarily disabled for compilation
    println!("Notification: {} - {}", title, body);
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct RunnerStatus { running: bool }

#[tauri::command]
fn get_runner_status() -> RunnerStatus { RunnerStatus { running: true } }

static RUNNING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn start_runner() { RUNNING.store(true, Ordering::SeqCst); }

#[tauri::command]
fn stop_runner() { RUNNING.store(false, Ordering::SeqCst); }

#[tauri::command]
fn runner_status() -> RunnerStatus { RunnerStatus { running: RUNNING.load(Ordering::SeqCst) } }

// System Tray & Autostart
#[tauri::command]
fn enable_autostart() -> Result<(), String> {
    // Temporarily disabled for compilation
    println!("Enable autostart");
    Ok(())
}

#[tauri::command]
fn disable_autostart() -> Result<(), String> {
    // Temporarily disabled for compilation
    println!("Disable autostart");
    Ok(())
}

#[tauri::command]
fn is_autostart_enabled() -> Result<bool, String> {
    // Temporarily disabled for compilation
    println!("Check autostart status");
    Ok(false)
}




// Settings
#[tauri::command]
fn save_settings(json: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    db.execute(
        "INSERT INTO settings(id, json) VALUES(?, ?) ON CONFLICT(id) DO UPDATE SET json=excluded.json",
        params!["singleton", json],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_settings() -> Result<Option<String>, String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.prepare("SELECT json FROM settings WHERE id='singleton'").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let json: String = row.get(0).map_err(|e| e.to_string())?;
        Ok(Some(json))
    } else { Ok(None) }
}

// Strategies
#[tauri::command]
fn list_strategies() -> Result<Vec<String>, String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.prepare("SELECT id, name, enabled, params, created_at, updated_at FROM strategies ORDER BY created_at DESC").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut strategies = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let name: String = row.get(1).map_err(|e| e.to_string())?;
        let enabled: i32 = row.get(2).map_err(|e| e.to_string())?;
        let params: String = row.get(3).map_err(|e| e.to_string())?;
        let created_at: i64 = row.get(4).map_err(|e| e.to_string())?;
        let updated_at: i64 = row.get(5).map_err(|e| e.to_string())?;
        
        let strategy = serde_json::json!({
            "id": id,
            "name": name,
            "enabled": enabled == 1,
            "params": serde_json::from_str::<serde_json::Value>(&params).unwrap_or(serde_json::json!({})),
            "created_at": created_at,
            "updated_at": updated_at
        });
        strategies.push(strategy.to_string());
    }
    Ok(strategies)
}

#[tauri::command]
fn create_strategy(id: String, name: String, enabled: bool, paramsJson: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    db.execute(
        "INSERT INTO strategies(id, name, enabled, params, created_at, updated_at) VALUES(?, ?, ?, ?, ?, ?)",
        params![id, name, if enabled { 1 } else { 0 }, paramsJson, chrono::Utc::now().timestamp(), chrono::Utc::now().timestamp()],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn update_strategy(id: String, name: Option<String>, enabled: Option<bool>, paramsJson: Option<String>) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    
    if let Some(name) = name {
        db.execute("UPDATE strategies SET name = ?, updated_at = ? WHERE id = ?", 
            params![name, chrono::Utc::now().timestamp(), id]).map_err(|e| e.to_string())?;
    }
    
    if let Some(enabled) = enabled {
        db.execute("UPDATE strategies SET enabled = ?, updated_at = ? WHERE id = ?", 
            params![if enabled { 1i32 } else { 0i32 }, chrono::Utc::now().timestamp(), id]).map_err(|e| e.to_string())?;
    }
    
    if let Some(params_json) = paramsJson {
        db.execute("UPDATE strategies SET params = ?, updated_at = ? WHERE id = ?", 
            params![params_json, chrono::Utc::now().timestamp(), id]).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

#[tauri::command]
fn delete_strategy(id: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    db.execute("DELETE FROM strategies WHERE id = ?", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

// Alerts
#[tauri::command]
fn get_alerts() -> Result<Vec<String>, String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.prepare("SELECT id, strategy_id, symbol, side, strength, reason, meta, created_at, dedupe_key, acknowledged FROM alerts ORDER BY created_at DESC LIMIT 100").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut alerts = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let strategy_id: Option<String> = row.get(1).map_err(|e| e.to_string())?;
        let symbol: Option<String> = row.get(2).map_err(|e| e.to_string())?;
        let side: Option<String> = row.get(3).map_err(|e| e.to_string())?;
        let strength: Option<f64> = row.get(4).map_err(|e| e.to_string())?;
        let reason: String = row.get(5).map_err(|e| e.to_string())?;
        let meta: String = row.get(6).map_err(|e| e.to_string())?;
        let created_at: i64 = row.get(7).map_err(|e| e.to_string())?;
        let dedupe_key: Option<String> = row.get(8).map_err(|e| e.to_string())?;
        let acknowledged: i32 = row.get(9).map_err(|e| e.to_string())?;
        
        let alert = serde_json::json!({
            "id": id,
            "strategyId": strategy_id,
            "symbol": symbol,
            "side": side,
            "strength": strength,
            "reason": reason,
            "meta": serde_json::from_str::<serde_json::Value>(&meta).unwrap_or(serde_json::json!({})),
            "createdAt": created_at,
            "dedupeKey": dedupe_key,
            "read": acknowledged == 1
        });
        alerts.push(alert.to_string());
    }
    Ok(alerts)
}

#[tauri::command]
fn insert_alert(json: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let alert: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    
    db.execute(
        "INSERT INTO alerts(id, strategy_id, symbol, side, strength, reason, meta, created_at, dedupe_key, acknowledged) VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            alert["id"].as_str().unwrap_or(""),
            alert["strategyId"].as_str(),
            alert["symbol"].as_str(),
            alert["side"].as_str(),
            alert["strength"].as_f64(),
            alert["reason"].as_str().unwrap_or(""),
            alert["meta"].to_string(),
            alert["createdAt"].as_i64().unwrap_or(chrono::Utc::now().timestamp()),
            alert["dedupeKey"].as_str(),
            0
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn acknowledge_alert(id: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    db.execute("UPDATE alerts SET acknowledged = 1 WHERE id = ?", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

// Backtests
#[tauri::command]
fn insert_backtest(json: String) -> Result<(), String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let backtest: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    
    db.execute(
        "INSERT INTO backtests(id, strategy_id, params, start, end, timeframe, metrics, created_at) VALUES(?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            backtest["id"].as_str().unwrap_or(""),
            backtest["strategyId"].as_str().unwrap_or(""),
            backtest["params"].to_string(),
            backtest["start"].as_i64(),
            backtest["end"].as_i64(),
            backtest["timeframe"].as_str().unwrap_or("1d"),
            backtest["metrics"].to_string(),
            backtest["createdAt"].as_i64().unwrap_or(chrono::Utc::now().timestamp())
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn list_backtests() -> Result<Vec<String>, String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.prepare("SELECT id, strategy_id, params, start, end, timeframe, metrics, created_at FROM backtests ORDER BY created_at DESC").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut backtests = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let strategy_id: String = row.get(1).map_err(|e| e.to_string())?;
        let params: String = row.get(2).map_err(|e| e.to_string())?;
        let start: Option<i64> = row.get(3).map_err(|e| e.to_string())?;
        let end: Option<i64> = row.get(4).map_err(|e| e.to_string())?;
        let timeframe: String = row.get(5).map_err(|e| e.to_string())?;
        let metrics: String = row.get(6).map_err(|e| e.to_string())?;
        let created_at: i64 = row.get(7).map_err(|e| e.to_string())?;
        
        let backtest = serde_json::json!({
            "id": id,
            "strategyId": strategy_id,
            "params": serde_json::from_str::<serde_json::Value>(&params).unwrap_or(serde_json::json!({})),
            "start": start,
            "end": end,
            "timeframe": timeframe,
            "metrics": serde_json::from_str::<serde_json::Value>(&metrics).unwrap_or(serde_json::json!({})),
            "createdAt": created_at
        });
        backtests.push(backtest.to_string());
    }
    Ok(backtests)
}

#[tauri::command]
fn get_backtest_detail(id: String) -> Result<Option<String>, String> {
    let db = DB.lock().map_err(|e| e.to_string())?;
    let mut stmt = db.prepare("SELECT id, strategy_id, params, start, end, timeframe, metrics, created_at FROM backtests WHERE id = ?").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([id]).map_err(|e| e.to_string())?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: String = row.get(0).map_err(|e| e.to_string())?;
        let strategy_id: String = row.get(1).map_err(|e| e.to_string())?;
        let params: String = row.get(2).map_err(|e| e.to_string())?;
        let start: Option<i64> = row.get(3).map_err(|e| e.to_string())?;
        let end: Option<i64> = row.get(4).map_err(|e| e.to_string())?;
        let timeframe: String = row.get(5).map_err(|e| e.to_string())?;
        let metrics: String = row.get(6).map_err(|e| e.to_string())?;
        let created_at: i64 = row.get(7).map_err(|e| e.to_string())?;
        
        let backtest = serde_json::json!({
            "id": id,
            "strategyId": strategy_id,
            "params": serde_json::from_str::<serde_json::Value>(&params).unwrap_or(serde_json::json!({})),
            "start": start,
            "end": end,
            "timeframe": timeframe,
            "metrics": serde_json::from_str::<serde_json::Value>(&metrics).unwrap_or(serde_json::json!({})),
            "createdAt": created_at
        });
        Ok(Some(backtest.to_string()))
    } else {
        Ok(None)
    }
}

// Keychain/Secure Storage Commands
#[tauri::command]
fn store_secret(service: String, account: String, password: String) -> Result<(), String> {
    let entry = Entry::new(&service, &account).map_err(|e| e.to_string())?;
    entry.set_password(&password).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_secret(service: String, account: String) -> Result<Option<String>, String> {
    let entry = Entry::new(&service, &account).map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn delete_secret(service: String, account: String) -> Result<(), String> {
    let entry = Entry::new(&service, &account).map_err(|e| e.to_string())?;
    match entry.delete_password() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()), // Already deleted, that's fine
        Err(e) => Err(e.to_string()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            notify,
            get_runner_status,
            start_runner,
            stop_runner,
            runner_status,
            enable_autostart,
            disable_autostart,
            is_autostart_enabled,
            save_settings,
            get_settings,
            list_strategies,
            create_strategy,
            update_strategy,
            delete_strategy,
            get_alerts,
            insert_alert,
            acknowledge_alert,
            insert_backtest,
            list_backtests,
            get_backtest_detail,
            store_secret,
            get_secret,
            delete_secret
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
