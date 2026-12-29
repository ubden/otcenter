//! A connection of its own for one step of a load. The monitoring connection is shared by
//! many devices and cannot send commands.

use std::time::Duration;

use otc_core::DriverError;
use rumqttc::{
    AsyncClient, Event, EventLoop, Packet as Incoming, PublishOptions, QoS, SubscribeFilter,
    SubscribeReasonCode,
};
use tokio::{
    sync::mpsc,
    task::JoinHandle,
    time::{Instant, timeout_at},
};

use super::{
    super::{
        super::{
            hub::MAX_PAYLOAD,
            permit::Packet,
            settings::Settings,
            trouble::{Fault, Trouble, Why},
        },
        wire::{Reply, Status, parse},
    },
    permit::{ANSWERS, Allowed, check},
};

/// Messages that wait to be looked at. While it is full, nothing more is read.
const WAITING: usize = 64;

pub enum News {
    /// `None` when it does not follow the contract.
    Status(Option<Status>),
    Reply(Reply),
}

/// Dropping it ends the connection.
pub struct Link {
    client: AsyncClient,
    broker: String,
    news: mpsc::Receiver<Result<News, Why>>,
    reader: JoinHandle<()>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl Link {
    /// Connects and listens to the board. Is not tried a second time.
    pub async fn open(settings: &Settings, board: &str, patience: Duration) -> Result<Self, Fault> {
        let until = Instant::now() + patience;
        let trouble = |why| {
            Fault::Broker(Trouble {
                broker: settings.address(),
                why,
            })
        };
        let head = format!("otc/v1/{board}/");
        let filters: Vec<String> = ANSWERS.iter().map(|a| format!("{head}{a}")).collect();
        check(board, &Packet::Subscribe(filters.clone()))?;
        match timeout_at(until, settings.is_known_host()).await {
            Ok(true) => {}
            Ok(false) => return Err(trouble(Why::NoSuchHost)),
            Err(_) => return Err(trouble(Why::Silent)),
        }
        let (client, events) = settings.client().map_err(|e| trouble(Why::of_tls(&e)))?;
        let (out, news) = mpsc::channel(WAITING);
        let mut link = Self {
            client,
            broker: settings.address(),
            news,
            reader: tokio::spawn(read(events, head, out)),
        };
        let filters = filters
            .into_iter()
            .map(|f| SubscribeFilter::new(f, QoS::AtLeastOnce));
        let asked = link.client.subscribe_many_tracked(filters).await;
        let notice = asked.map_err(|_| trouble(Why::Dropped))?;
        // The client keeps an unanswered request, so its notice alone would not tell that
        // the connection has ended.
        let answer = async {
            tokio::select! {
                answer = notice.wait_async() => answer.ok(),
                _ = &mut link.reader => None,
            }
        };
        match timeout_at(until, answer).await {
            Err(_) => Err(trouble(Why::Silent)),
            Ok(Some(answer)) => {
                let open = |c: &SubscribeReasonCode| matches!(c, SubscribeReasonCode::Success(_));
                if answer.return_codes.iter().all(open) {
                    return Ok(link);
                }
                Err(DriverError::Protected(format!(
                    "the MQTT broker does not let this account read otc/v1/{board}/"
                ))
                .into())
            }
            // The reason is the last thing that was noted.
            Ok(None) => loop {
                match link.next(until).await {
                    Ok(Some(_)) => {}
                    Ok(None) => return Err(trouble(Why::Dropped)),
                    Err(t) => return Err(Fault::Broker(t)),
                }
            },
        }
    }

    fn trouble(&self, why: Why) -> Trouble {
        Trouble {
            broker: self.broker.clone(),
            why,
        }
    }

    /// The next message of the board, or `None` when time is over.
    pub async fn next(&mut self, until: Instant) -> Result<Option<News>, Trouble> {
        // A flood of messages must not hold up the time.
        if Instant::now() >= until {
            return Ok(None);
        }
        match timeout_at(until, self.news.recv()).await {
            Err(_) => Ok(None),
            Ok(Some(Ok(news))) => Ok(Some(news)),
            Ok(Some(Err(why))) => Err(self.trouble(why)),
            Ok(None) => Err(self.trouble(Why::Dropped)),
        }
    }

    /// The only place where a command is handed to the client library.
    pub async fn send(&self, command: Allowed) -> Result<(), Trouble> {
        let options = PublishOptions::new(QoS::AtLeastOnce).retain(false);
        self.client
            .publish(command.topic, command.payload, options)
            .await
            .map_err(|_| self.trouble(Why::Dropped))
    }
}

async fn read(mut events: EventLoop, head: String, out: mpsc::Sender<Result<News, Why>>) {
    loop {
        let news = match events.poll().await {
            Ok(Event::Incoming(Incoming::Publish(p))) => match understand(&head, &p) {
                Some(news) => Ok(news),
                None => continue,
            },
            Ok(_) => continue,
            Err(e) => Err(Why::of(&e).unwrap_or(Why::Refused)),
        };
        let over = news.is_err();
        if out.send(news).await.is_err() || over {
            return;
        }
    }
}

fn understand(head: &str, message: &rumqttc::Publish) -> Option<News> {
    let topic = std::str::from_utf8(&message.topic).ok()?;
    let payload = match message.payload.len() {
        0..=MAX_PAYLOAD => &message.payload[..],
        _ => b"",
    };
    match topic.strip_prefix(head)? {
        "status" => Some(News::Status(parse(payload))),
        what => {
            let id = what.strip_prefix("reply/")?;
            let reply = parse::<Reply>(payload).filter(|r| r.id == id)?;
            Some(News::Reply(reply))
        }
    }
}
