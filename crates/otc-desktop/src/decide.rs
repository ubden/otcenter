//! What to do next, from what can be seen on this computer. Nothing here touches anything.

use std::time::Duration;

/// What the address of the server says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    OtCenter,
    /// Something answers, but it is not OTCenter.
    Other,
    /// Takes the connection and says nothing, like a server that still opens its data.
    Silent,
    Nobody,
}

/// The Windows service of the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Missing,
    /// With the code of its last end.
    Stopped(u32),
    /// Starting or stopping.
    Changing,
    Running,
}

/// The program that takes connections at the address of the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listener {
    /// It is gone again, or Windows does not say who it is.
    Unknown,
    /// `own`: it belongs to the person at this window.
    Program { process: u32, own: bool },
}

/// Whether to believe somebody who answers as OTCenter. Every person at this computer can take
/// the address while the service does not run, and would learn the password that is typed in.
/// `process` is the one of the service. Without a service nobody knows who should answer.
pub fn believed(service: Service, process: Option<u32>, listener: Listener) -> Answer {
    match (service, listener) {
        (Service::Missing, _) | (_, Listener::Program { own: true, .. }) => Answer::OtCenter,
        (_, Listener::Program { process: at, .. }) if process == Some(at) => Answer::OtCenter,
        // The service answers a moment before Windows says that it runs.
        (Service::Changing, _) | (_, Listener::Unknown) => Answer::Silent,
        _ => Answer::Other,
    }
}

/// The server that this program has started itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    None,
    Running,
    /// It could not be started at all.
    NotStarted(String),
    /// With its exit code and its own words.
    Ended(Option<i32>, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub answer: Answer,
    pub service: Service,
    /// otcenter.exe lies in the folder of this program.
    pub beside: bool,
    pub child: Child,
    /// Since the first look, or since a person has pressed a button.
    pub waited: Duration,
    /// Somebody has asked for the service, and Windows has agreed.
    pub asked: bool,
    /// The setup of OTCenter is open.
    pub updating: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Show the interface.
    Open,
    /// Start the otcenter.exe beside this program.
    StartServer,
    /// Say how things are, and look again.
    Tell(Notice),
}

/// What the start page says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// The setup puts a new server in the place of this one.
    Updating,
    Starting,
    /// It takes longer than usual.
    StillStarting,
    ServiceStarting,
    /// With the exit code when it has not ended by itself in peace.
    ServiceStopped(Option<u32>),
    ServiceSilent,
    PortTaken,
    NoServer,
    DataInUse,
    ServerEnded(Option<i32>, String),
    ServerNotStarted(String),
}

/// Exit code of the server when another one works with the same data folder.
const IN_USE: i32 = 5;
/// The service has not run since it was installed or since the computer was started.
const NEVER_STARTED: u32 = 1077;
/// A large database takes a while after an update.
const PATIENCE: Duration = Duration::from_secs(60);
const USUAL: Duration = Duration::from_secs(10);
/// Longest time that an update explains why nobody answers. It takes about half a minute, and
/// much longer only where a large database gets a new form.
const UPDATE: Duration = Duration::from_secs(15 * 60);
/// Between the consent of a person and the first sign of the service.
const REACTION: Duration = Duration::from_secs(5);

pub fn decide(seen: &Seen) -> Step {
    let late = seen.waited >= PATIENCE;
    let tell = |notice| Step::Tell(notice);
    let starting = || {
        tell(match seen.waited < USUAL {
            true => Notice::Starting,
            false => Notice::StillStarting,
        })
    };
    match (seen.answer, &seen.child, seen.service) {
        (Answer::OtCenter, ..) => Step::Open,
        // The service is stopped on purpose, and a second server would take its data away.
        (_, child, _) if seen.updating && *child != Child::Running && seen.waited < UPDATE => {
            tell(Notice::Updating)
        }
        (Answer::Other, ..) => tell(Notice::PortTaken),
        (_, Child::Running, _) => starting(),
        (_, _, Service::Running) if late => tell(Notice::ServiceSilent),
        (_, _, Service::Running | Service::Changing) => tell(Notice::ServiceStarting),
        (_, _, Service::Stopped(_)) if seen.asked && seen.waited < REACTION => {
            tell(Notice::ServiceStarting)
        }
        (_, _, Service::Stopped(code)) => {
            let bad = ![0, NEVER_STARTED].contains(&code);
            tell(Notice::ServiceStopped(bad.then_some(code)))
        }
        // Another OTCenter that is still opening its data, or a program that never answers.
        (Answer::Silent, ..) if late => tell(Notice::PortTaken),
        (Answer::Silent, ..) => starting(),
        (_, Child::Ended(Some(IN_USE), _), _) => tell(Notice::DataInUse),
        (_, Child::Ended(code, words), _) => tell(Notice::ServerEnded(*code, words.clone())),
        (_, Child::NotStarted(why), _) => tell(Notice::ServerNotStarted(why.clone())),
        (_, Child::None, _) if seen.beside => Step::StartServer,
        (_, Child::None, _) => tell(Notice::NoServer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nothing() -> Seen {
        Seen {
            answer: Answer::Nobody,
            service: Service::Missing,
            beside: true,
            child: Child::None,
            waited: Duration::ZERO,
            asked: false,
            updating: false,
        }
    }

    fn after(seconds: u64) -> Seen {
        Seen {
            waited: Duration::from_secs(seconds),
            ..nothing()
        }
    }

    #[test]
    fn whoever_answers_as_otcenter_is_used() {
        for service in [Service::Missing, Service::Stopped(1), Service::Running] {
            for child in [
                Child::None,
                Child::Running,
                Child::Ended(Some(5), String::new()),
            ] {
                let seen = Seen {
                    answer: Answer::OtCenter,
                    service,
                    child,
                    ..after(300)
                };
                assert_eq!(decide(&seen), Step::Open);
            }
        }
    }

    #[test]
    fn only_the_service_answers_for_the_service() {
        let program = |process, own| Listener::Program { process, own };
        let running = |listener| believed(Service::Running, Some(7), listener);
        assert_eq!(running(program(7, false)), Answer::OtCenter);
        assert_eq!(running(program(8, false)), Answer::Other);
        assert_eq!(running(Listener::Unknown), Answer::Silent);
        // The person has started it by hand, to look for a fault.
        assert_eq!(running(program(8, true)), Answer::OtCenter);
        for service in [Service::Stopped(0), Service::Stopped(1)] {
            assert_eq!(believed(service, None, program(8, false)), Answer::Other);
        }
        let changing = believed(Service::Changing, None, program(8, false));
        assert_eq!(changing, Answer::Silent);
        let alone = believed(Service::Missing, None, program(8, false));
        assert_eq!(alone, Answer::OtCenter);
    }

    #[test]
    fn a_strange_program_is_never_shown() {
        let seen = Seen {
            answer: Answer::Other,
            ..nothing()
        };
        assert_eq!(decide(&seen), Step::Tell(Notice::PortTaken));
        let silent = |seconds| Seen {
            answer: Answer::Silent,
            ..after(seconds)
        };
        assert_eq!(decide(&silent(1)), Step::Tell(Notice::Starting));
        assert_eq!(decide(&silent(61)), Step::Tell(Notice::PortTaken));
    }

    #[test]
    fn a_server_of_our_own_only_without_a_service() {
        assert_eq!(decide(&nothing()), Step::StartServer);
        let alone = Seen {
            beside: false,
            ..nothing()
        };
        assert_eq!(decide(&alone), Step::Tell(Notice::NoServer));
        for service in [Service::Stopped(0), Service::Changing, Service::Running] {
            for answer in [Answer::Nobody, Answer::Silent] {
                for seconds in [0, 30, 300] {
                    let seen = Seen {
                        service,
                        answer,
                        ..after(seconds)
                    };
                    assert_ne!(decide(&seen), Step::StartServer, "{seen:?}");
                }
            }
        }
    }

    #[test]
    fn nothing_is_broken_during_an_update() {
        let with = |service, answer, seconds| {
            decide(&Seen {
                service,
                answer,
                updating: true,
                ..after(seconds)
            })
        };
        let updating = Step::Tell(Notice::Updating);
        for service in [
            Service::Missing,
            Service::Stopped(0),
            Service::Stopped(1067),
            Service::Changing,
            Service::Running,
        ] {
            for answer in [Answer::Nobody, Answer::Silent, Answer::Other] {
                for seconds in [0, 30, 300] {
                    assert_eq!(with(service, answer, seconds), updating, "{service:?}");
                }
                // A setup that waits for a person explains nothing any more.
                assert_ne!(with(service, answer, 1000), updating, "{service:?}");
            }
            assert_eq!(with(service, Answer::OtCenter, 0), Step::Open);
        }
        // This server is not the one that is replaced.
        let own = Seen {
            child: Child::Running,
            updating: true,
            ..after(1)
        };
        assert_eq!(decide(&own), Step::Tell(Notice::Starting));
    }

    #[test]
    fn a_stopped_service_is_offered_not_started() {
        let stopped = |code, asked, seconds| {
            decide(&Seen {
                service: Service::Stopped(code),
                asked,
                ..after(seconds)
            })
        };
        let quiet = Step::Tell(Notice::ServiceStopped(None));
        assert_eq!(stopped(0, false, 0), quiet);
        assert_eq!(stopped(NEVER_STARTED, false, 90), quiet);
        // Windows needs a moment after the consent.
        assert_eq!(stopped(0, true, 1), Step::Tell(Notice::ServiceStarting));
        let failed = Step::Tell(Notice::ServiceStopped(Some(1066)));
        assert_eq!(stopped(1066, true, 6), failed);
    }

    #[test]
    fn a_running_service_gets_time() {
        let running = |seconds| {
            decide(&Seen {
                service: Service::Running,
                ..after(seconds)
            })
        };
        assert_eq!(running(30), Step::Tell(Notice::ServiceStarting));
        assert_eq!(running(60), Step::Tell(Notice::ServiceSilent));
    }

    #[test]
    fn our_server_is_started_once_until_somebody_says_again() {
        let with = |child, seconds| {
            decide(&Seen {
                child,
                ..after(seconds)
            })
        };
        assert_eq!(with(Child::Running, 1), Step::Tell(Notice::Starting));
        assert_eq!(with(Child::Running, 20), Step::Tell(Notice::StillStarting));
        let ended = |code| with(Child::Ended(code, "why".into()), 2);
        assert_eq!(ended(Some(IN_USE)), Step::Tell(Notice::DataInUse));
        assert_eq!(
            ended(Some(1)),
            Step::Tell(Notice::ServerEnded(Some(1), "why".into()))
        );
        assert_eq!(
            with(Child::NotStarted("no".into()), 2),
            Step::Tell(Notice::ServerNotStarted("no".into()))
        );
    }
}
