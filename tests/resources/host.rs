#![forbid(unsafe_code)]
include!("module.rs");

use aion::*;
use std::{cell::RefCell, rc::Rc};

struct Payload(char, Rc<RefCell<String>>);

impl Drop for Payload {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

#[cfg(target_os = "linux")]
fn check_file() {
    use std::{fs::File, os::fd::AsRawFd, path::PathBuf};
    let file = File::open("module.rs").unwrap();
    let fd = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
    assert!(fd.exists());
    assert_eq!(aion_fail(Resource(file)), Err("E-DOMAIN-STOP"));
    assert!(!fd.exists());
}

fn main() {
    let events = Rc::new(RefCell::new(String::new()));
    let own = |id| Resource(Payload(id, events.clone()));
    let expect = |order: &str| assert_eq!(events.take(), order);

    for (first, discarded, kept) in [(true, "b", "a"), (false, "a", "b")] {
        let returned = aion_choose(own('a'), own('b'), first).unwrap();
        expect(discarded);
        drop(returned);
        expect(kept);
    }

    assert_eq!(aion_replace(own('a'), own('b'), own('c')), Ok(true));
    expect("acb");
    assert_eq!(aion_restore(own('a'), own('b')), Ok(true));
    expect("ab");
    assert_eq!(aion_finish(own('a'), own('b'), own('c')), Ok(true));
    expect("cab");
    assert_eq!(aion_fail(own('a')), Err("E-DOMAIN-STOP"));
    expect("a");
    assert_eq!(
        aion_partial(own('a'), own('b'), own('c')),
        Err("E-DOMAIN-STOP")
    );
    expect("bac");
    assert_eq!(
        aion_overflow(own('a'), own('b'), i32::MAX),
        Err("E-OVERFLOW")
    );
    expect("ba");
    assert_eq!(
        aion_failedReplacement(own('a'), own('b')).err(),
        Some("E-DOMAIN-REPLACE")
    );
    expect("ba");
    assert_eq!(Rc::strong_count(&events), 1);
    #[cfg(target_os = "linux")]
    check_file();
    println!("cleanup-ok");
}
