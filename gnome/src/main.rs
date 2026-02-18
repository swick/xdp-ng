use std::sync::OnceLock;

use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow};
use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;
use zlink::connection::Socket;
use zlink::service::MethodReply;
use zlink::unix::Stream;
use zlink::{Call, Connection, Reply, ReplyError, Service};
use anyhow::{Context, Result};
use listen_fds::{ListenFds};

fn main() -> Result<()> {
    let listen_fds = unsafe { ListenFds::new() }?;
    runtime().block_on(service(listen_fds))
}

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Runtime::new().expect("Setting up tokio runtime needs to succeed.")
    })
}

struct PortalExample {
}

impl PortalExample {
    fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "method", content = "parameters")]
enum PortalExampleMethod {
    #[serde(rename = "org.freedesktop.portal.Example.Prompt")]
    Prompt,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum PortalExampleReply {
    Result,
}

#[derive(Debug, Clone, PartialEq, ReplyError)]
#[zlink(interface = "org.freedesktop.portal.Example")]
pub enum PortalExampleError {}

impl Service for PortalExample {
    type MethodCall<'de> = PortalExampleMethod;
    type ReplyParams<'ser> = PortalExampleReply;
    type ReplyStreamParams = ();
    type ReplyStream = futures_util::stream::Empty<zlink::Reply<()>>;
    type ReplyError<'ser> = PortalExampleError;

    async fn handle<'service, Sock: Socket>(
        &'service mut self,
        call: &'service Call<Self::MethodCall<'_>>,
        conn: &mut Connection<Sock>,
    ) -> MethodReply<Self::ReplyParams<'service>, Self::ReplyStream, Self::ReplyError<'service>> {
        match call.method() {
            PortalExampleMethod::Prompt => {
                run_app();
                MethodReply::Single(Some(PortalExampleReply::Result))
            },
        }
    }
}

async fn service<'de, S: Service>(mut listen_fds: ListenFds, mut service: S) -> Result<()> {
    let mut varlink_fds = listen_fds.take("varlink");
    let owned_fd = varlink_fds.nth(0).context("Not socket activated")?;
    let std_stream: std::os::unix::net::UnixStream = owned_fd.into();
    std_stream.set_nonblocking(true)?;
    let tokio_stream: tokio::net::UnixStream = tokio::net::UnixStream::from_std(std_stream)?;
    let zlink_stream: zlink::unix::Stream = tokio_stream.into();

    let mut connection: Connection<Stream> = Connection::new(zlink_stream);

    //loop {
        let (call, _) = connection.receive_call().await?;
        //let r = service.handle(&call, &mut connection).await;
        // match r {
        //     MethodReply::Single(r) => {
        //         connection.send_reply(&Reply::new(r), Vec::new()).await?
        //     },
        //     MethodReply::Error(e) => {
        //         connection.send_error(&e, Vec::new()).await?
        //     },
        //     MethodReply::Multi(_) => (),
        // }
    //}

    Ok(())
}

fn run_app() -> Reply<()> {
    let app = Application::builder()
        .application_id("org.example.HelloWorld")
        .build();

    app.connect_activate(|app| {
        // We create the main window.
        let window = ApplicationWindow::builder()
            .application(app)
            .default_width(320)
            .default_height(200)
            .title("Hello, World!")
            .build();

        // Show the window.
        window.present();
    });

    app.run();

    Reply::new(None)
}