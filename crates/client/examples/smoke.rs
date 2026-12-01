//! cargo run -p imperial-client --example smoke -- http://127.0.0.1:8792 admin admin
//! Signs in, prints the snapshot's headline, follows the live feed for 5 s.
use imperial_client::*;
use std::sync::Arc;

struct Print;
impl ImperialListener for Print {
    fn on_snapshot(&self, s: imperial_protocol::AppSnapshot) {
        println!("live: {:?} powered={} rssi={:?}", s.connection, s.status.powered_on, s.link_quality.rssi_dbm);
    }
    fn on_link(&self, state: LinkState) {
        println!("link: {state:?}");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dir = std::env::temp_dir().join("imperial-client-smoke");
    let c = ImperialClient::new(a[0].clone(), dir.to_string_lossy().into());
    block_on(async {
        println!("auth: {:?}", c.auth_status().await);
        println!("sign in: {:?}", c.sign_in(a[1].clone(), a[2].clone()).await);
        let s = c.snapshot().await.expect("snapshot");
        println!("snapshot: {:?}, {} routines, {} captures", s.connection, s.routines.len(), s.captures.len());
    });
    c.clone().start_live(Arc::new(Print));
    std::thread::sleep(std::time::Duration::from_secs(5));
    c.stop_live();
}
