//! A backup file on its way back into the CPU: function manual "Web server", 11/2026,
//! pages 107 and 283 to 286. The CPU takes the file twice. After the first time it erases
//! its load memory and starts again with few methods, after the second time it starts with
//! the restored project.

use std::{collections::BTreeMap, time::Duration};

use serde_json::json;

use super::{
    State, Ticket, User,
    rpc::{Outcome, Params, only, text},
};
use crate::http::Seen;

/// What the web server offers without a project. The manual only says that there are few
/// methods; these are the ones that its steps need.
pub const OFFERED: [&str; 7] = [
    "Api.Browse",
    "Api.BrowseTickets",
    "Api.CloseTicket",
    "Api.Login",
    "Api.Logout",
    "Api.Ping",
    "Plc.RestoreBackup",
];

/// From the end of the check, or of the upload, to the restart.
const NOTICE: Duration = Duration::from_millis(300);

/// What a backup file holds. A test makes one with [`State::pack`].
#[derive(Debug, Clone)]
pub struct Project {
    file: Vec<u8>,
    blocks: BTreeMap<String, Vec<u8>>,
    text_lists: Vec<u8>,
    users: Vec<User>,
}

/// What goes wrong once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Accident {
    #[default]
    None,
    /// The ticket ends in this state after the upload.
    Fails(&'static str),
    /// The CPU keeps the program that it had, although it took the file.
    KeepsOld,
}

impl State {
    /// The backup file of the present state, which this CPU takes back.
    pub fn pack(&mut self) -> Vec<u8> {
        let file = self.image.clone();
        self.projects.retain(|p| p.file != file);
        self.projects.push(Project {
            file: file.clone(),
            blocks: self.blocks.clone(),
            text_lists: self.text_lists.clone(),
            users: self.users.clone(),
        });
        file
    }

    /// What the first half of a restore leaves behind.
    pub fn erase(&mut self, only_user: &str) {
        self.formats += 1;
        self.waits_for_project = true;
        self.blocks.clear();
        self.text_lists.clear();
        self.users.retain(|u| u.name == only_user);
    }

    pub fn block(&self, name: &str) -> Option<&[u8]> {
        self.blocks.get(name).map(Vec::as_slice)
    }

    /// The connection breaks during an upload. For the first half the head of the file can be
    /// enough: the CPU goes on although the rest is missing.
    pub fn receive_part(&mut self, is_enough: bool) {
        let at = self.now() + NOTICE;
        let Some(ticket) = self.tickets.iter_mut().find(|t| t.is_restore) else {
            return;
        };
        ticket.state = "ongoing";
        ticket.bytes = 8192;
        if is_enough {
            ticket.state = "rebooting_format";
            self.restarting = Some((at, None));
        }
    }

    pub(super) fn is_away(&self) -> bool {
        self.now() < self.away_until
    }

    /// Restarts that are due.
    pub(super) fn pass_time(&mut self) {
        let due = self.restarting.as_ref().is_some_and(|r| r.0 <= self.now());
        if !due {
            return;
        }
        let (at, project) = self.restarting.take().expect("it is due");
        self.away_until = at + self.restart_takes;
        self.sessions.clear();
        self.tickets.clear();
        match project {
            // Everything is erased, and only the user stays who has started this.
            None => {
                let who = self.restored_by.clone().unwrap_or_default();
                self.erase(&who);
            }
            Some(project) => {
                self.activations += 1;
                self.waits_for_project = false;
                self.image = project.file;
                self.blocks = project.blocks;
                self.text_lists = project.text_lists;
                self.users = project.users;
            }
        }
    }

    pub(super) fn restore_backup(
        &mut self,
        token: &str,
        user: Option<&str>,
        params: &Params,
    ) -> Outcome {
        only(params, &["password"])?;
        let password = text(params, "password")?;
        let known = self.users.iter().find(|u| Some(u.name.as_str()) == user);
        if password != known.map_or("", |u| u.password.as_str()) {
            return Err(1005);
        }
        if self.is_write_protected {
            return Err(5);
        }
        match self.tickets.first() {
            Some(t) if t.is_restore => return Err(1001),
            Some(_) => return Err(1000),
            None => {}
        }
        if self.mode != "stop" {
            return Err(1004);
        }
        self.restored_by = user.map(Into::into);
        let id = self.secret();
        self.tickets.push(Ticket {
            id: id.clone(),
            token: token.into(),
            state: "waiting",
            bytes: 0,
            made_in_stop: false,
            is_restore: true,
        });
        Ok(json!(id))
    }

    /// The end point of the ticket with the whole file. No token is needed here.
    pub(super) fn take_in(&mut self, request: &Seen) -> (u16, String, Vec<u8>) {
        let none = |status| (status, String::new(), vec![]);
        if request.header("content-type") != "application/octet-stream" {
            return none(400);
        }
        let id = request.query.get("id");
        let project = self.projects.iter().find(|p| p.file == request.body);
        let project = project.cloned();
        let is_second = self.waits_for_project;
        let accident = std::mem::take(&mut self.accident);
        let at = self.now() + NOTICE;
        let Some(ticket) = self.tickets.iter_mut().find(|t| Some(&t.id) == id) else {
            return none(404);
        };
        if !ticket.is_restore || ticket.state != "waiting" {
            return none(404);
        }
        ticket.bytes = request.body.len();
        let project = match (accident, project) {
            (Accident::Fails(state), _) => {
                ticket.state = state;
                return none(200);
            }
            (_, None) => {
                ticket.state = "failed_invalid";
                return none(200);
            }
            (_, Some(project)) => project,
        };
        ticket.state = match is_second {
            true => "rebooting",
            false => "rebooting_format",
        };
        let project = match accident {
            Accident::KeepsOld => Project {
                blocks: [("OB1".to_owned(), b"another".to_vec())].into(),
                ..project
            },
            _ => project,
        };
        self.restarting = Some((at, is_second.then_some(project)));
        none(200)
    }
}
