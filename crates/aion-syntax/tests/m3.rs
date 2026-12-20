use aion_syntax::check;

const API: &str = "module test;
fn read(x:&Resource)->bool{return true;}
fn write(x:&mut Resource)->bool{return true;}
fn take(x:Resource)->bool{return true;}
fn pair(x:&Resource,b:bool)->bool{return b;}
fn send()->bool effects [network]{return true;}
";

fn accept(body: &str) {
    check(&format!("{API}{body}")).unwrap();
}
fn reject(body: &str, code: &str) {
    let source = format!("{API}{body}");
    let errors = check(&source).unwrap_err();
    assert_eq!(errors.len(), 1, "{body}: {errors:?}");
    assert_eq!(errors[0].code, code, "{body}");
}

#[test]
fn moves_track_the_first_transfer() {
    let err = check("module x; fn f(x:Resource)->Resource{\nlet y=x;\nreturn x;}").unwrap_err();
    assert_eq!(err[0].code, "E-OWN-001");
    assert_eq!(err[0].span.start.line, 3);
    assert_eq!(err[0].related.as_ref().unwrap().start.line, 2);
    reject(
        "fn f(r:Resource)->bool{let ok=take(r);return read(&r);}",
        "E-OWN-001",
    );
}
#[test]
fn reinitialization_and_copy() {
    accept("fn f(x:Resource,y:Resource)->Resource{var r=x;let z=r;r=y;return r;}");
    accept("fn f(x:i32)->i32{let y=x;return x+y;}");
    reject(
        "fn f(x:Resource,y:Resource)->bool{return x==y;}",
        "E-TYPE-001",
    );
}
#[test]
fn branch_states_fork_after_condition() {
    accept("fn f(x:Resource)->Resource{if read(&x){return x;}else{return x;}}");
    reject(
        "fn f(x:Resource)->bool{if take(x){return read(&x);}else{return false;}}",
        "E-OWN-001",
    );
}
#[test]
fn loans_last_until_the_enclosing_call_finishes() {
    accept(
        "fn f(x:Resource)->Resource{var r=x;let b=pair(&r,read(&r));let c=write(&mut r);return r;}",
    );
    for expr in ["take(r)", "write(&mut r)", "pair(&r,take(r))"] {
        reject(
            &format!("fn f(x:Resource)->bool{{var r=x;return pair(&r,{expr});}}"),
            "E-OWN-002",
        );
    }
    reject(
        "fn g(r:&mut Resource,b:bool)->bool{return b;} fn f(x:Resource)->bool{var r=x;return g(&mut r,read(&r));}",
        "E-OWN-002",
    );
}
#[test]
fn borrows_cannot_escape_or_gain_exclusivity() {
    accept("fn f(r:&mut Resource)->bool{let b=write(&mut r);return read(&r);}");
    reject("fn f(x:&Resource)->Resource{return x;}", "E-OWN-003");
    reject("fn f(x:Resource)->bool{return write(&mut x);}", "E-OWN-003");
    reject(
        "fn f(x:&Resource)->bool{return write(&mut x);}",
        "E-OWN-003",
    );
    reject("fn f(x:Resource)->&Resource{return &x;}", "E-PARSE-001");
}
#[test]
fn effects_follow_forward_and_recursive_calls() {
    accept(
        "fn f()->bool effects [network,clock]{return g();} fn g()->bool effects [network]{if send(){return true;}else{return g();}}",
    );
    reject(
        "fn f()->bool{return g();} fn g()->bool effects [network]{return send();}",
        "E-EFFECT-001",
    );
    reject(
        "fn f()->bool effects [clock]{if true{return true;}else{return send();}}",
        "E-EFFECT-001",
    );
    reject(
        "fn f()->bool effects [unknown]{return true;}",
        "E-PARSE-001",
    );
    reject(
        "fn f()->bool effects [clock,clock]{return true;}",
        "E-PARSE-001",
    );
}
