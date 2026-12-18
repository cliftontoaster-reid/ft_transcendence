use dionysus_proto::dionysus::chat::v1::{Message, ServerFrame};
use dionysus_proto::dionysus::common::v1::Uuid;
use dionysus_proto::dionysus::playback::v1::PlaybackState;
use dionysus_proto::dionysus::room::v1::Room;
use dionysus_proto::dionysus::user::v1::User;
use dionysus_proto::google::r#type::DateTime;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{RwLock, mpsc};

pub type ConnId = u64;

#[derive(Clone)]
pub struct AppState {
  pub inner: Arc<RwLock<InnerState>>,
  pub history_limit: usize,
}

pub struct InnerState {
  pub channels: HashMap<Vec<u8>, Channel>,
  pub connections: HashMap<ConnId, Connection>,
  pub next_conn: ConnId,
}

pub struct Channel {
  pub room: Room,
  pub members: HashSet<Vec<u8>>,
  pub subscribers: HashMap<ConnId, mpsc::Sender<ServerFrame>>,
  pub history: VecDeque<Message>,
  pub playback_state: Option<PlaybackState>,
}

pub struct Connection {
  pub user_id: Option<Vec<u8>>,
  pub user: Option<User>,
  pub channels: HashSet<Vec<u8>>,
  pub sender: mpsc::Sender<ServerFrame>,
}

impl AppState {
  pub fn new(history_limit: usize) -> Self {
    Self {
      inner: Arc::new(RwLock::new(InnerState {
        channels: HashMap::new(),
        connections: HashMap::new(),
        next_conn: 1,
      })),
      history_limit,
    }
  }

  pub async fn register_connection(&self, sender: mpsc::Sender<ServerFrame>) -> ConnId {
    let mut state = self.inner.write().await;
    let id = state.next_conn;
    state.next_conn += 1;
    state.connections.insert(
      id,
      Connection {
        user_id: None,
        user: None,
        channels: HashSet::new(),
        sender,
      },
    );
    id
  }

  pub async fn remove_connection(&self, conn_id: ConnId) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut state = self.inner.write().await;
    let mut affected = Vec::new();
    if let Some(conn) = state.connections.remove(&conn_id) {
      for channel_id in &conn.channels {
        let user_id = conn.user_id.as_ref();
        let still_connected = user_id.is_some_and(|user_id| {
          state.connections.values().any(|other| {
            other.user_id.as_ref() == Some(user_id) && other.channels.contains(channel_id)
          })
        });
        if let Some(channel) = state.channels.get_mut(channel_id) {
          channel.subscribers.remove(&conn_id);
          if let Some(user_id) = user_id
            && !still_connected
          {
            channel.members.remove(user_id);
            remove_participant(&mut channel.room, user_id);
            affected.push((channel_id.clone(), user_id.clone()));
          }
        }
      }
    }
    affected
  }

  pub async fn identify(&self, conn_id: ConnId, user_id: Vec<u8>, user: Option<User>) {
    let mut state = self.inner.write().await;
    if let Some(conn) = state.connections.get_mut(&conn_id) {
      conn.user_id = Some(user_id);
      conn.user = user;
    }
  }

  pub async fn join(
    &self,
    conn_id: ConnId,
    channel_id: Vec<u8>,
    room_name: String,
  ) -> Result<JoinResult, String> {
    let mut state = self.inner.write().await;
    let (user_id, user) = {
      let conn = state
        .connections
        .get(&conn_id)
        .ok_or("unknown connection")?;
      (
        conn.user_id.clone().ok_or("not identified")?,
        conn.user.clone(),
      )
    };
    let sender = state
      .connections
      .get(&conn_id)
      .map(|c| c.sender.clone())
      .ok_or("unknown connection")?;

    let channel = state
      .channels
      .entry(channel_id.clone())
      .or_insert_with(|| Channel {
        room: Room {
          id: Some(dionysus_proto::dionysus::room::v1::RoomId {
            value: Some(Uuid {
              value: channel_id.clone().into(),
            }),
          }),
          name: room_name,
          participant: Vec::new(),
          age: 0,
        },
        members: HashSet::new(),
        subscribers: HashMap::new(),
        history: VecDeque::new(),
        playback_state: None,
      });

    channel.members.insert(user_id.clone());
    if let Some(user) = user.clone() {
      let already = channel.room.participant.iter().any(|p| {
        p.id
          .as_ref()
          .and_then(|i| i.value.as_ref())
          .map(|u| u.value.as_slice())
          == Some(user_id.as_slice())
      });
      if !already {
        channel.room.participant.push(user);
      }
    }

    channel.subscribers.insert(conn_id, sender);

    let snapshot = dionysus_proto::dionysus::chat::v1::ChannelSnapshot {
      room: Some(channel.room.clone()),
      recent_messages: channel.history.iter().cloned().collect(),
    };
    let playback_state = channel
      .playback_state
      .clone()
      .unwrap_or_else(|| PlaybackState {
        room_id: Some(dionysus_proto::dionysus::room::v1::RoomId {
          value: Some(Uuid {
            value: channel_id.clone().into(),
          }),
        }),
        position_seconds: 0.0,
        is_playing: false,
        updated_at_unix_ms: current_timestamp_unix_ms(),
        revision: 0,
      });

    if let Some(conn) = state.connections.get_mut(&conn_id) {
      conn.channels.insert(channel_id.clone());
    }
    let joined_user = state.connections.get(&conn_id).and_then(|c| c.user.clone());

    Ok(JoinResult {
      snapshot,
      user: joined_user,
      playback_state,
    })
  }

  pub async fn update_playback(
    &self,
    conn_id: ConnId,
    room_id: Vec<u8>,
    position_seconds: f64,
    is_playing: bool,
  ) -> Result<PlaybackState, String> {
    let mut state = self.inner.write().await;
    let channel = state.channels.get_mut(&room_id).ok_or("unknown channel")?;
    if !channel.subscribers.contains_key(&conn_id) {
      return Err("not in channel".to_string());
    }

    let revision = channel.playback_state.as_ref().map_or(1, |playback_state| {
      playback_state.revision.saturating_add(1)
    });
    let playback_state = PlaybackState {
      room_id: Some(dionysus_proto::dionysus::room::v1::RoomId {
        value: Some(Uuid {
          value: room_id.into(),
        }),
      }),
      position_seconds,
      is_playing,
      updated_at_unix_ms: current_timestamp_unix_ms(),
      revision,
    };
    channel.playback_state = Some(playback_state.clone());
    Ok(playback_state)
  }

  pub async fn leave(&self, conn_id: ConnId, channel_id: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let mut state = self.inner.write().await;
    let user_id = state
      .connections
      .get(&conn_id)
      .and_then(|c| c.user_id.clone())
      .ok_or_else(|| "not identified".to_string())?;
    if let Some(conn) = state.connections.get_mut(&conn_id) {
      conn.channels.remove(channel_id);
    }

    let still_connected = state
      .connections
      .values()
      .any(|other| other.user_id.as_ref() == Some(&user_id) && other.channels.contains(channel_id));
    if let Some(channel) = state.channels.get_mut(channel_id) {
      channel.subscribers.remove(&conn_id);
      if !still_connected {
        channel.members.remove(&user_id);
        remove_participant(&mut channel.room, &user_id);
      }
    }
    Ok((!still_connected).then_some(user_id))
  }

  pub async fn send_message(
    &self,
    conn_id: ConnId,
    room_id: Vec<u8>,
    text: String,
    replies_to: Option<dionysus_proto::dionysus::chat::v1::MessageId>,
  ) -> Result<Message, String> {
    let mut state = self.inner.write().await;
    let user_id = {
      let conn = state
        .connections
        .get(&conn_id)
        .ok_or("unknown connection")?;
      conn.user_id.clone().ok_or("not identified")?
    };
    let channel = state.channels.get_mut(&room_id).ok_or("unknown channel")?;
    if !channel.subscribers.contains_key(&conn_id) {
      return Err("not in channel".to_string());
    }
    let id_bytes = uuid::Uuid::new_v4().as_bytes().to_vec();
    let now = current_timestamp();
    let msg = Message {
      id: Some(dionysus_proto::dionysus::chat::v1::MessageId {
        value: Some(Uuid {
          value: id_bytes.into(),
        }),
      }),
      sender_id: Some(dionysus_proto::dionysus::user::v1::UserId {
        value: Some(Uuid {
          value: user_id.clone().into(),
        }),
      }),
      room_id: Some(dionysus_proto::dionysus::room::v1::RoomId {
        value: Some(Uuid {
          value: room_id.clone().into(),
        }),
      }),
      message: text,
      replies_to,
      created_at: Some(now.clone()),
      updated_at: Some(now),
    };
    channel.history.push_back(msg.clone());
    while channel.history.len() > self.history_limit {
      channel.history.pop_front();
    }
    Ok(msg)
  }

  pub async fn edit_message(
    &self,
    conn_id: ConnId,
    msg_id: Vec<u8>,
    new_text: String,
  ) -> Result<(Message, Vec<u8>), String> {
    let mut state = self.inner.write().await;
    let user_id = state
      .connections
      .get(&conn_id)
      .and_then(|c| c.user_id.clone())
      .ok_or_else(|| "not identified".to_string())?;

    for channel in state.channels.values_mut() {
      if let Some(pos) = channel.history.iter().position(|m| {
        m.id
          .as_ref()
          .and_then(|i| i.value.as_ref())
          .map(|u| u.value.as_slice())
          == Some(msg_id.as_slice())
      }) {
        let m = &mut channel.history[pos];
        let sender = m
          .sender_id
          .as_ref()
          .and_then(|s| s.value.as_ref())
          .map(|u| u.value.as_slice());
        if sender != Some(user_id.as_slice()) {
          return Err("not owner".to_string());
        }
        m.message = new_text;
        let now = current_timestamp();
        m.updated_at = Some(now);
        // Return the message and the channel_id for broadcasting
        let channel_id = channel
          .room
          .id
          .as_ref()
          .and_then(|i| i.value.as_ref())
          .map(|u| u.value.clone())
          .unwrap_or_default();
        return Ok((m.clone(), channel_id));
      }
    }
    Err("message not found".to_string())
  }

  pub async fn delete_message(
    &self,
    conn_id: ConnId,
    msg_id: Vec<u8>,
    room_id_opt: Option<Vec<u8>>,
  ) -> Result<Vec<u8>, String> {
    let mut state = self.inner.write().await;
    let user_id = state
      .connections
      .get(&conn_id)
      .and_then(|c| c.user_id.clone())
      .ok_or_else(|| "not identified".to_string())?;

    let channels_iter: Box<dyn Iterator<Item = &mut Channel> + '_> = match room_id_opt {
      Some(ref rid) => Box::new(state.channels.get_mut(rid).into_iter()),
      None => Box::new(state.channels.values_mut()),
    };

    for channel in channels_iter {
      if let Some(pos) = channel.history.iter().position(|m| {
        m.id
          .as_ref()
          .and_then(|i| i.value.as_ref())
          .map(|u| u.value.as_slice())
          == Some(msg_id.as_slice())
      }) {
        let sender = channel.history[pos]
          .sender_id
          .as_ref()
          .and_then(|s| s.value.as_ref())
          .map(|u| u.value.as_slice());
        if sender != Some(user_id.as_slice()) {
          return Err("not owner".to_string());
        }
        channel.history.remove(pos);
        let channel_id = channel
          .room
          .id
          .as_ref()
          .and_then(|i| i.value.as_ref())
          .map(|u| u.value.to_vec())
          .unwrap_or_default();
        return Ok(channel_id);
      }
    }

    Err("message not found".to_string())
  }

  pub async fn subscribers(&self, channel_id: &[u8]) -> Vec<mpsc::Sender<ServerFrame>> {
    let state = self.inner.read().await;
    state
      .channels
      .get(channel_id)
      .map(|c| c.subscribers.values().cloned().collect())
      .unwrap_or_default()
  }

  pub async fn broadcast(&self, channel_id: &[u8], frame: ServerFrame) {
    let subs = self.subscribers(channel_id).await;
    for tx in subs {
      let _ = tx.try_send(frame.clone());
    }
  }
}

fn remove_participant(room: &mut Room, user_id: &[u8]) {
  room.participant.retain(|participant| {
    participant
      .id
      .as_ref()
      .and_then(|id| id.value.as_ref())
      .is_none_or(|id| id.value.as_slice() != user_id)
  });
}

pub struct JoinResult {
  pub snapshot: dionysus_proto::dionysus::chat::v1::ChannelSnapshot,
  pub user: Option<User>,
  pub playback_state: PlaybackState,
}

fn current_timestamp_unix_ms() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_millis()
    .min(i64::MAX as u128) as i64
}

fn current_timestamp() -> DateTime {
  let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default();
  let secs = now.as_secs() as i64;
  let nanos = now.subsec_nanos();

  // Simple conversion from unix timestamp to date components
  // Using a basic algorithm (not handling leap seconds perfectly, but good enough)
  let days = secs / 86400;
  let mut year = 1970;
  let mut remaining_days = days;

  // Approximate year calculation
  while remaining_days >= 365 {
    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let days_in_year = if is_leap { 366 } else { 365 };
    if remaining_days >= days_in_year {
      remaining_days -= days_in_year;
      year += 1;
    } else {
      break;
    }
  }

  // Month/day calculation (simplified)
  let month_days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
  let mut month = 1;
  let mut day = 1;
  let mut rem = remaining_days;

  for (i, &md) in month_days.iter().enumerate() {
    let dim = if i == 1 && is_leap { 29 } else { md };
    if rem >= dim {
      rem -= dim;
      month += 1;
    } else {
      day = rem + 1;
      break;
    }
  }

  let seconds_of_day = secs % 86400;
  let hours = (seconds_of_day / 3600) as i32;
  let minutes = ((seconds_of_day % 3600) / 60) as i32;
  let seconds = (seconds_of_day % 60) as i32;

  DateTime {
    year,
    month,
    day: day as i32,
    hours,
    minutes,
    seconds,
    nanos: nanos as i32,
    time_offset: None,
  }
}

#[cfg(test)]
mod tests {
  use super::{AppState, ConnId};
  use dionysus_proto::dionysus::common::v1::Uuid;
  use dionysus_proto::dionysus::user::v1::{User, UserId};
  use tokio::sync::mpsc;

  async fn join_global(state: &AppState, user_id: &[u8]) -> ConnId {
    let (sender, _receiver) = mpsc::channel(8);
    let conn_id = state.register_connection(sender).await;
    state
      .identify(
        conn_id,
        user_id.to_vec(),
        Some(User {
          id: Some(UserId {
            value: Some(Uuid {
              value: user_id.to_vec(),
            }),
          }),
          username: String::new(),
          display_name: String::new(),
          bio: String::new(),
          avatar_url: String::new(),
          age: None,
          banner_url: String::new(),
        }),
      )
      .await;
    state
      .join(conn_id, b"global".to_vec(), "global".to_string())
      .await
      .unwrap();
    conn_id
  }

  #[tokio::test]
  async fn user_remains_online_until_their_last_connection_leaves() {
    let state = AppState::new(10);
    let user_id = vec![1; 16];
    let first = join_global(&state, &user_id).await;
    let second = join_global(&state, &user_id).await;

    assert_eq!(state.leave(first, b"global").await.unwrap(), None);
    assert_eq!(
      state.remove_connection(second).await,
      vec![(b"global".to_vec(), user_id)]
    );

    let inner = state.inner.read().await;
    let channel = inner.channels.get(b"global".as_slice()).unwrap();
    assert!(channel.room.participant.is_empty());
  }

  #[tokio::test]
  async fn watch_playback_state_is_shared_and_included_for_new_members() {
    let state = AppState::new(10);
    let room_id = b"watch:room-id".to_vec();
    let first_user = vec![1; 16];
    let (first_sender, _first_receiver) = mpsc::channel(8);
    let first_conn = state.register_connection(first_sender).await;
    state
      .identify(
        first_conn,
        first_user.clone(),
        Some(User {
          id: Some(UserId {
            value: Some(Uuid {
              value: first_user.into(),
            }),
          }),
          username: String::new(),
          display_name: String::new(),
          bio: String::new(),
          avatar_url: String::new(),
          age: None,
          banner_url: String::new(),
        }),
      )
      .await;

    let initial = state
      .join(first_conn, room_id.clone(), "watch room".to_string())
      .await
      .unwrap()
      .playback_state;
    assert_eq!(initial.position_seconds, 0.0);
    assert!(!initial.is_playing);
    assert_eq!(initial.revision, 0);

    let updated = state
      .update_playback(first_conn, room_id.clone(), 42.5, true)
      .await
      .unwrap();
    assert_eq!(updated.position_seconds, 42.5);
    assert!(updated.is_playing);
    assert_eq!(updated.revision, 1);

    let paused = state
      .update_playback(first_conn, room_id.clone(), 45.0, false)
      .await
      .unwrap();
    assert_eq!(paused.position_seconds, 45.0);
    assert!(!paused.is_playing);
    assert_eq!(paused.revision, 2);

    let second_user = vec![2; 16];
    let (second_sender, _second_receiver) = mpsc::channel(8);
    let second_conn = state.register_connection(second_sender).await;
    state
      .identify(
        second_conn,
        second_user.clone(),
        Some(User {
          id: Some(UserId {
            value: Some(Uuid {
              value: second_user.into(),
            }),
          }),
          username: String::new(),
          display_name: String::new(),
          bio: String::new(),
          avatar_url: String::new(),
          age: None,
          banner_url: String::new(),
        }),
      )
      .await;
    let joining_state = state
      .join(second_conn, room_id.clone(), "watch room".to_string())
      .await
      .unwrap()
      .playback_state;
    assert_eq!(joining_state.position_seconds, 45.0);
    assert!(!joining_state.is_playing);
    assert_eq!(joining_state.revision, 2);

    let (outsider_sender, _outsider_receiver) = mpsc::channel(8);
    let outsider_conn = state.register_connection(outsider_sender).await;
    assert!(
      state
        .update_playback(outsider_conn, room_id, 0.0, false)
        .await
        .is_err()
    );
  }
}
