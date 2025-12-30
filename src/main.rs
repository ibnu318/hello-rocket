#[macro_use] extern crate rocket;

use rocket::fs::{FileServer, relative};
use rocket::{fs::NamedFile, response::Redirect};

// A route to serve the main index.html file at the root URL "/"
#[get("/")]
async fn index() -> Option<NamedFile> {
    NamedFile::open(relative!("static/index.html")).await.ok()
}

// Optionally, you can use FileServer to mount the entire directory
#[launch]
fn rocket() -> _ {
    rocket::build()
        // Mount the index route
        .mount("/", routes![index])
        // Mount the entire 'static' directory under the URL path '/static'
        // Files inside 'static' are now accessible at /static/filename.ext
        .mount("/static", FileServer::from(relative!("static")))
}
