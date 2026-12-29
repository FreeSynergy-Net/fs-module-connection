//! Kit rows of the door: it answers for ONE account, connects only to the judged list, and checks again at every hop.
//!
//! Pattern: Fake object - a scripted resolver and a scripted transport that record what they were asked.

use std::cell::{Cell, RefCell};
use std::net::IpAddr;

use fs_connection_contract::{
    Ability, AccountId, Answer, EgressDoor, Refusal, RefusalCode, Request, ServiceEndpoint,
};
use fs_module_connection::{Door, Origin, Reason, Reply, Resolver, Transport};

/// Answers from a list, one entry per look; the last entry repeats.
struct Looks {
    answers: Vec<&'static str>,
    asked: Cell<usize>,
}

impl Resolver for Looks {
    fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, Reason> {
        let at = self.asked.get().min(self.answers.len() - 1);
        self.asked.set(self.asked.get() + 1);
        Ok(vec![self.answers[at].parse().expect("a test address")])
    }
}

/// Answers from a script and records the addresses and paths it was asked for.
struct Script {
    replies: RefCell<Vec<Reply>>,
    seen: RefCell<Vec<(Vec<IpAddr>, String)>>,
}

impl Transport for Script {
    fn exchange(
        &self,
        to: &[IpAddr],
        _origin: &Origin,
        path: &str,
        _request: &Request,
    ) -> Result<Reply, Refusal> {
        self.seen.borrow_mut().push((to.to_vec(), path.to_owned()));
        let mut replies = self.replies.borrow_mut();
        if replies.is_empty() {
            return Err(Refusal::new(RefusalCode::Failed));
        }
        Ok(replies.remove(0))
    }
}

fn script(replies: Vec<Reply>) -> Script {
    Script {
        replies: RefCell::new(replies),
        seen: RefCell::new(Vec::new()),
    }
}

fn ok() -> Reply {
    Reply::Answer(Answer::new(b"fine".to_vec()).expect("a small answer"))
}

fn redirect(to: &str) -> Reply {
    Reply::Redirect(to.to_owned())
}

fn door<'a>(resolver: &'a Looks, transport: &'a Script) -> Door<'a> {
    let id = AccountId::parse("work-mail").expect("a name");
    let endpoint = ServiceEndpoint::parse("https://api.example.org/v1/inbox").expect("an endpoint");
    Door::new(id, endpoint, 3, resolver, transport)
}

fn request() -> Request {
    Request::new(Ability::parse("feed.read").expect("a word"), Vec::new()).expect("a request")
}

fn looks(answers: Vec<&'static str>) -> Looks {
    Looks {
        answers,
        asked: Cell::new(0),
    }
}

#[test]
fn the_door_belongs_to_one_account() {
    let (resolver, transport) = (looks(vec!["93.184.216.34"]), script(vec![ok()]));
    assert_eq!(door(&resolver, &transport).account().as_str(), "work-mail");
}

#[test]
fn an_answer_comes_back_and_the_transport_got_exactly_the_judged_list_and_the_stored_path() {
    let (resolver, transport) = (looks(vec!["93.184.216.34"]), script(vec![ok()]));
    let answer = door(&resolver, &transport)
        .send(&request())
        .expect("an answer");
    assert_eq!(answer.body(), b"fine");
    let seen = transport.seen.borrow();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0].0,
        vec!["93.184.216.34".parse::<IpAddr>().expect("an address")]
    );
    assert_eq!(seen[0].1, "/v1/inbox");
}

#[test]
fn a_private_answer_refuses_before_the_transport_is_called() {
    let (resolver, transport) = (looks(vec!["10.0.0.5"]), script(vec![ok()]));
    let refused = door(&resolver, &transport)
        .send(&request())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::BadAddress);
    assert!(transport.seen.borrow().is_empty(), "nothing was sent");
}

#[test]
fn a_redirect_inside_the_origin_is_followed_after_a_new_look_at_the_name() {
    let (resolver, transport) = (
        looks(vec!["93.184.216.34"]),
        script(vec![redirect("/v2/inbox"), ok()]),
    );
    assert!(door(&resolver, &transport).send(&request()).is_ok());
    assert_eq!(resolver.asked.get(), 2, "one look per hop");
    assert_eq!(transport.seen.borrow()[1].1, "/v2/inbox");
}

#[test]
fn a_name_that_rebinds_between_two_hops_is_refused_at_the_second() {
    let (resolver, transport) = (
        looks(vec!["93.184.216.34", "127.0.0.1"]),
        script(vec![redirect("/next"), ok()]),
    );
    let refused = door(&resolver, &transport)
        .send(&request())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::BadAddress);
    assert_eq!(
        transport.seen.borrow().len(),
        1,
        "the second exchange never happened"
    );
}

#[test]
fn a_redirect_to_another_host_is_refused_and_the_lease_never_goes_there() {
    let (resolver, transport) = (
        looks(vec!["93.184.216.34"]),
        script(vec![redirect("https://evil.example/x"), ok()]),
    );
    let refused = door(&resolver, &transport)
        .send(&request())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::BadAddress);
    assert_eq!(transport.seen.borrow().len(), 1);
}

#[test]
fn the_fourth_redirect_is_refused() {
    let hops = vec![
        redirect("/a"),
        redirect("/b"),
        redirect("/c"),
        redirect("/d"),
        ok(),
    ];
    let (resolver, transport) = (looks(vec!["93.184.216.34"]), script(hops));
    let refused = door(&resolver, &transport)
        .send(&request())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::BadAddress);
    assert_eq!(
        transport.seen.borrow().len(),
        4,
        "the first exchange and three allowed hops"
    );
}

#[test]
fn the_transports_own_refusal_passes_through_unchanged() {
    let (resolver, transport) = (looks(vec!["93.184.216.34"]), script(Vec::new()));
    let refused = door(&resolver, &transport)
        .send(&request())
        .expect_err("refused");
    assert_eq!(refused.code(), RefusalCode::Failed);
}

#[test]
fn the_reasons_map_to_the_closed_codes_of_the_contract() {
    assert_eq!(
        Refusal::from(Reason::Private).code(),
        RefusalCode::BadAddress
    );
    assert_eq!(
        Refusal::from(Reason::Redirect).code(),
        RefusalCode::BadAddress
    );
    assert_eq!(
        Refusal::from(Reason::Unresolved).code(),
        RefusalCode::Failed
    );
}

#[test]
fn an_endpoint_without_a_path_is_asked_at_the_root() {
    let (resolver, transport) = (looks(vec!["93.184.216.34"]), script(vec![ok()]));
    let id = AccountId::parse("work-mail").expect("a name");
    let endpoint = ServiceEndpoint::parse("https://api.example.org").expect("an endpoint");
    let door = Door::new(id, endpoint, 3, &resolver, &transport);
    assert!(door.send(&request()).is_ok());
    assert_eq!(transport.seen.borrow()[0].1, "/");
}
