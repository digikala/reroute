//! Many requests at once in a process that starts with the few open files macOS gives an
//! app. The limit belongs to the whole process, so this has a test binary to itself.
#![cfg(unix)]

use bytes::Bytes;
use http_body_util::Full;
use hyper::service::service_fn;
use hyper::Response;
use hyper_util::rt::TokioIo;
use reroute_core::{Engine, Rules, Settings};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::Barrier;

/// What macOS gives an app started from the Dock or the Finder.
const APP_LIMIT: libc::rlim_t = 256;

/// The client, the proxy and the server all run here, so each request takes four sockets:
/// well over [`APP_LIMIT`] together.
const REQUESTS: usize = 100;

fn open_files_limit() -> libc::rlimit {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid rlimit for getrlimit to fill in.
    assert_eq!(
        unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) },
        0
    );
    limit
}

/// A server that answers only once [`REQUESTS`] requests have reached it, so that all of
/// them are open at the same time.
async fn spawn_waiting_origin() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let everyone = Arc::new(Barrier::new(REQUESTS));
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                tokio::time::sleep(Duration::from_millis(10)).await;
                continue;
            };
            let everyone = Arc::clone(&everyone);
            tokio::spawn(async move {
                let service = service_fn(move |_| {
                    let everyone = Arc::clone(&everyone);
                    async move {
                        everyone.wait().await;
                        Ok::<_, Infallible>(Response::new(Full::new(Bytes::from("ok"))))
                    }
                });
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(stream), service)
                    .await;
            });
        }
    });
    port
}

#[tokio::test(flavor = "multi_thread")]
async fn many_requests_at_once_do_not_run_out_of_files() {
    let mut limit = open_files_limit();
    limit.rlim_cur = APP_LIMIT;
    // SAFETY: `limit` is a valid rlimit, which setrlimit only reads.
    assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) }, 0);

    let origin = spawn_waiting_origin().await;
    let dir = tempfile::tempdir().unwrap();
    let port = {
        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        probe.local_addr().unwrap().port()
    };
    let engine = Engine::new(
        dir.path(),
        Settings {
            port,
            allow_lan: false,
            ..Settings::default()
        },
        Rules::default(),
    )
    .unwrap();
    assert!(open_files_limit().rlim_cur > APP_LIMIT);
    let status = engine.start().await;
    assert!(status.running, "{:?}", status.error);

    let client = reqwest::Client::builder()
        .proxy(reqwest::Proxy::http(format!("http://127.0.0.1:{port}")).unwrap())
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap();
    let requests = (0..REQUESTS).map(|n| {
        let client = client.clone();
        // By name, so that every connection needs a lookup.
        let url = format!("http://localhost:{origin}/{n}");
        async move {
            let response = client.get(url).send().await.map_err(|e| e.to_string())?;
            let status = response.status();
            let body = response.text().await.map_err(|e| e.to_string())?;
            if status == 200 {
                Ok(())
            } else {
                Err(format!("{status}: {body}"))
            }
        }
    });
    let failures: Vec<String> = futures::future::join_all(requests)
        .await
        .into_iter()
        .filter_map(Result::err)
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {REQUESTS} failed, the first with: {}",
        failures.len(),
        failures[0]
    );
}
