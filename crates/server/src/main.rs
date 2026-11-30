use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sim_core::{tech::TechDef, GalaxyState, GameCommand};
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use sync_crdt::{CrdtMetadata, GameCrdtStore};
use tactical::{ActionPreview, ReachableTile, TacticalAction};
use tokio::sync::broadcast;
use tower_http::{cors::CorsLayer, services::ServeDir};
use tracing::{error, info};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
enum ServerMessage {
    StateUpdate {
        state: GalaxyState,
        tech_tree: Vec<TechDef>,
        crdt: CrdtMetadata,
        empire_note: String,
    },
    ActionPreviewResult {
        battle_id: u32,
        preview: ActionPreview,
    },
    ReachableTilesResult {
        battle_id: u32,
        unit_id: u32,
        tiles: Vec<ReachableTile>,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum ClientMessage {
    Command {
        command: GameCommand,
    },
    PreviewAction {
        battle_id: u32,
        action: TacticalAction,
    },
    GetReachable {
        battle_id: u32,
        unit_id: u32,
    },
    SetEmpireNote {
        empire_id: u32,
        note: String,
    },
    ResetGame,
}

struct InnerState {
    galaxy: GalaxyState,
    crdt: GameCrdtStore,
    db: Connection,
}

struct AppState {
    inner: Mutex<InnerState>,
    tx: broadcast::Sender<String>,
}

impl AppState {
    fn snapshot_payload(inner: &InnerState) -> String {
        let msg = ServerMessage::StateUpdate {
            state: inner.galaxy.clone(),
            tech_tree: GalaxyState::tech_tree(),
            crdt: inner.crdt.metadata(inner.galaxy.tick),
            empire_note: inner.crdt.get_empire_note(1),
        };
        serde_json::to_string(&msg).unwrap_or_default()
    }

    fn persist_snapshot(inner: &InnerState) {
        if let Ok(bytes) = inner.crdt.export_snapshot() {
            let _ = inner.db.execute(
                "INSERT OR REPLACE INTO snapshots (id, tick, data) VALUES (1, ?1, ?2)",
                rusqlite::params![inner.galaxy.tick as i64, bytes],
            );
        }
    }
}

fn init_db(path: &str) -> Connection {
    let conn = Connection::open(path).expect("failed to open sqlite db");
    conn.execute(
        "CREATE TABLE IF NOT EXISTS snapshots (id INTEGER PRIMARY KEY, tick INTEGER NOT NULL, data BLOB NOT NULL)",
        [],
    )
    .expect("failed to create snapshots table");
    conn
}

fn random_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42)
}

fn load_or_create(db: &Connection) -> (GalaxyState, GameCrdtStore) {
    let existing: Option<Vec<u8>> = db
        .query_row("SELECT data FROM snapshots WHERE id = 1", [], |row| row.get(0))
        .ok();

    if let Some(bytes) = existing {
        if let Ok(store) = GameCrdtStore::from_snapshot(&bytes) {
            if let Ok(Some(galaxy)) = store.read_galaxy_state() {
                info!("Restored campaign from CRDT snapshot at tick {}", galaxy.tick);
                return (galaxy, store);
            }
        }
    }

    let galaxy = GalaxyState::new_with_seed(random_seed());
    let store = GameCrdtStore::new(&galaxy).expect("failed to init CRDT store");
    (galaxy, store)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db = init_db("meridian.db");
    let (galaxy, crdt) = load_or_create(&db);
    let (tx, _) = broadcast::channel::<String>(64);

    let state = Arc::new(AppState {
        inner: Mutex::new(InnerState { galaxy, crdt, db }),
        tx,
    });

    // Background authoritative simulation tick loop
    let tick_state = Arc::clone(&state);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(1200));
        loop {
            interval.tick().await;
            let payload = {
                let mut inner = tick_state.inner.lock().unwrap();
                if inner.galaxy.paused {
                    continue;
                }
                let steps = inner.galaxy.speed.clamp(1, 4);
                for _ in 0..steps {
                    if inner.galaxy.paused {
                        break;
                    }
                    inner.galaxy.step_tick();
                }
                let galaxy_clone = inner.galaxy.clone();
                if let Err(e) = inner.crdt.write_state(&galaxy_clone) {
                    error!("CRDT commit failed: {}", e);
                }
                if inner.galaxy.tick % 5 == 0 {
                    AppState::persist_snapshot(&inner);
                }
                AppState::snapshot_payload(&inner)
            };
            let _ = tick_state.tx.send(payload);
        }
    });

    let app = Router::new()
        .route("/api/health", get(health_handler))
        .route("/api/state", get(state_handler))
        .route("/ws", get(ws_handler))
        .fallback_service(ServeDir::new("web/dist"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    info!("Meridian Rust + CRDT server listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "engine": "meridian-rust-crdt" }))
}

async fn state_handler(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let inner = state.inner.lock().unwrap();
    Json(serde_json::json!({
        "state": inner.galaxy,
        "crdt": inner.crdt.metadata(inner.galaxy.tick),
    }))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    // Send initial full state
    let initial = {
        let inner = state.inner.lock().unwrap();
        AppState::snapshot_payload(&inner)
    };
    if socket.send(Message::Text(initial.into())).await.is_err() {
        return;
    }

    let mut rx = state.tx.subscribe();

    loop {
        tokio::select! {
            broadcast_msg = rx.recv() => {
                match broadcast_msg {
                    Ok(text) => {
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
            incoming = socket.recv() => {
                let Some(Ok(msg)) = incoming else { break; };
                if let Message::Text(text) = msg {
                    match serde_json::from_str::<ClientMessage>(&text) {
                        Ok(ClientMessage::Command { command }) => {
                            let res = {
                                let mut inner = state.inner.lock().unwrap();
                                match inner.galaxy.apply_command(command) {
                                    Ok(()) => {
                                        let g = inner.galaxy.clone();
                                        let _ = inner.crdt.write_state(&g);
                                        AppState::persist_snapshot(&inner);
                                        Ok(AppState::snapshot_payload(&inner))
                                    }
                                    Err(e) => Err(e.to_string()),
                                }
                            };
                            match res {
                                Ok(payload) => {
                                    let _ = state.tx.send(payload);
                                }
                                Err(err_msg) => {
                                    let err = serde_json::to_string(&ServerMessage::Error { message: err_msg }).unwrap();
                                    let _ = socket.send(Message::Text(err.into())).await;
                                }
                            }
                        }
                        Ok(ClientMessage::PreviewAction { battle_id, action }) => {
                            let preview_opt = {
                                let inner = state.inner.lock().unwrap();
                                inner.galaxy.active_battles
                                    .iter()
                                    .find(|b| b.id == battle_id)
                                    .map(|b| b.preview_action(&action))
                            };
                            if let Some(preview) = preview_opt {
                                let msg = serde_json::to_string(&ServerMessage::ActionPreviewResult {
                                    battle_id,
                                    preview,
                                }).unwrap();
                                let _ = socket.send(Message::Text(msg.into())).await;
                            }
                        }
                        Ok(ClientMessage::GetReachable { battle_id, unit_id }) => {
                            let tiles_opt = {
                                let inner = state.inner.lock().unwrap();
                                inner.galaxy.active_battles
                                    .iter()
                                    .find(|b| b.id == battle_id)
                                    .map(|b| b.reachable_tiles(unit_id))
                            };
                            if let Some(tiles) = tiles_opt {
                                let msg = serde_json::to_string(&ServerMessage::ReachableTilesResult {
                                    battle_id,
                                    unit_id,
                                    tiles,
                                }).unwrap();
                                let _ = socket.send(Message::Text(msg.into())).await;
                            }
                        }
                        Ok(ClientMessage::SetEmpireNote { empire_id, note }) => {
                            let payload = {
                                let mut inner = state.inner.lock().unwrap();
                                let _ = inner.crdt.set_empire_note(empire_id, &note);
                                AppState::persist_snapshot(&inner);
                                AppState::snapshot_payload(&inner)
                            };
                            let _ = state.tx.send(payload);
                        }
                        Ok(ClientMessage::ResetGame) => {
                            let payload = {
                                let mut inner = state.inner.lock().unwrap();
                                inner.galaxy = GalaxyState::new_with_seed(random_seed());
                                inner.crdt = GameCrdtStore::new(&inner.galaxy).expect("reset crdt");
                                AppState::persist_snapshot(&inner);
                                AppState::snapshot_payload(&inner)
                            };
                            let _ = state.tx.send(payload);
                        }
                        Err(e) => {
                            let err = serde_json::to_string(&ServerMessage::Error {
                                message: format!("Invalid message: {}", e),
                            }).unwrap();
                            let _ = socket.send(Message::Text(err.into())).await;
                        }
                    }
                }
            }
        }
    }
}
