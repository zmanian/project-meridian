use loro::{ExportMode, LoroDoc, VersionVector};
use serde::{Deserialize, Serialize};
use sim_core::GalaxyState;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("loro error: {0}")]
    Loro(String),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrdtMetadata {
    pub tick: u64,
    pub op_count: usize,
    pub snapshot_bytes: usize,
    pub last_delta_bytes: usize,
}

/// Manages the Loro CRDT document backing both the authoritative World State projection
/// and conflict-free Empire Intent (policies, notes, queued orders).
pub struct GameCrdtStore {
    doc: LoroDoc,
    last_vv: VersionVector,
    last_delta_bytes: usize,
}

impl GameCrdtStore {
    pub fn new(initial: &GalaxyState) -> Result<Self, SyncError> {
        let doc = LoroDoc::new();
        let mut store = Self {
            doc,
            last_vv: VersionVector::default(),
            last_delta_bytes: 0,
        };
        store.write_state(initial)?;
        Ok(store)
    }

    pub fn from_snapshot(bytes: &[u8]) -> Result<Self, SyncError> {
        let doc = LoroDoc::new();
        doc.import(bytes)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        let last_vv = doc.oplog_vv();
        Ok(Self {
            doc,
            last_vv,
            last_delta_bytes: 0,
        })
    }

    /// Writes the latest authoritative simulation tick into the Loro CRDT document
    /// and returns the compact binary delta since the previous commit.
    pub fn write_state(&mut self, state: &GalaxyState) -> Result<Vec<u8>, SyncError> {
        let prev_vv = self.doc.oplog_vv();
        let map = self.doc.get_map("world");
        map.insert("tick", state.tick as i64)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        map.insert("paused", state.paused)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        map.insert("speed", state.speed as i64)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;

        let json = serde_json::to_string(state)?;
        map.insert("galaxy_json", json)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;

        self.doc.commit();
        let delta = self
            .doc
            .export(ExportMode::updates(&prev_vv))
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        self.last_vv = self.doc.oplog_vv();
        self.last_delta_bytes = delta.len();
        Ok(delta)
    }

    /// Merges an incoming client CRDT intent delta (e.g. alliance notes, offline queue edits).
    pub fn merge_client_update(&mut self, bytes: &[u8]) -> Result<(), SyncError> {
        self.doc
            .import(bytes)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        self.last_vv = self.doc.oplog_vv();
        Ok(())
    }

    /// Sets a conflict-free empire note inside the CRDT intent map.
    pub fn set_empire_note(&mut self, empire_id: u32, note: &str) -> Result<Vec<u8>, SyncError> {
        let prev_vv = self.doc.oplog_vv();
        let intent = self.doc.get_map("intent");
        intent
            .insert(&format!("note_{}", empire_id), note)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        self.doc.commit();
        let delta = self
            .doc
            .export(ExportMode::updates(&prev_vv))
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))?;
        self.last_vv = self.doc.oplog_vv();
        self.last_delta_bytes = delta.len();
        Ok(delta)
    }

    pub fn get_empire_note(&self, empire_id: u32) -> String {
        let intent = self.doc.get_map("intent");
        match intent.get(&format!("note_{}", empire_id)) {
            Some(loro::ValueOrContainer::Value(loro::LoroValue::String(s))) => s.to_string(),
            _ => String::new(),
        }
    }

    pub fn export_snapshot(&self) -> Result<Vec<u8>, SyncError> {
        self.doc
            .export(ExportMode::Snapshot)
            .map_err(|e| SyncError::Loro(format!("{:?}", e)))
    }

    pub fn read_galaxy_state(&self) -> Result<Option<GalaxyState>, SyncError> {
        let map = self.doc.get_map("world");
        match map.get("galaxy_json") {
            Some(loro::ValueOrContainer::Value(loro::LoroValue::String(s))) => {
                let state: GalaxyState = serde_json::from_str(s.as_ref())?;
                Ok(Some(state))
            }
            _ => Ok(None),
        }
    }

    pub fn metadata(&self, tick: u64) -> CrdtMetadata {
        let snapshot_bytes = self.export_snapshot().map(|b| b.len()).unwrap_or(0);
        CrdtMetadata {
            tick,
            op_count: self.doc.len_ops(),
            snapshot_bytes,
            last_delta_bytes: self.last_delta_bytes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crdt_snapshot_and_delta_roundtrip() {
        let mut galaxy = GalaxyState::new_vertical_slice();
        let mut store = GameCrdtStore::new(&galaxy).unwrap();
        let snap = store.export_snapshot().unwrap();
        assert!(!snap.is_empty());

        galaxy.step_tick();
        let delta = store.write_state(&galaxy).unwrap();
        assert!(!delta.is_empty());

        let mut replica = GameCrdtStore::from_snapshot(&snap).unwrap();
        replica.merge_client_update(&delta).unwrap();
        let restored = replica.read_galaxy_state().unwrap().unwrap();
        assert_eq!(restored.tick, galaxy.tick);
    }
}
