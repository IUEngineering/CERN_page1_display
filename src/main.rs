use std::env;
use std::fs::File;
use std::io::Write;
use std::time::Duration;
use thirtyfour::prelude::*;
use tokio::time::sleep;
use serde_json::json;

// How often (in milliseconds) each pane reloads the live Vistar page.
// Lower = more "live" but more network/CPU load. The LHC Vistar images
// only regenerate every few seconds server-side, so going much below
// ~3000ms gains little.
const REFRESH_MS: u64 = 3000;

#[tokio::main]
async fn main() -> WebDriverResult<()> {
    println!("Initializing the 4-way LHC Vistar Command Center...");

    // Define the 4 URLs you want to use in the dashboard
    let urls = [
        "https://op-webtools.web.cern.ch/vistar/vistars.php?usr=LHC1",
        "https://op-webtools.web.cern.ch/vistar/?usr=ADE",
        "https://op-webtools.web.cern.ch/vistar/?usr=ACCRTT",
        "https://op-webtools.web.cern.ch/vistar/?usr=LHCLUMINOSITY",
    ];

    // The panes are built and refreshed entirely in JavaScript. We only need
    // to inject the URL list and the refresh interval into the page; the rest
    // is a static template (kept as a raw string so we don't have to escape
    // every CSS/JS brace).
    let config_json = json!({ "urls": urls, "refreshMs": REFRESH_MS }).to_string();

    let html_head = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>LHC Dashboard</title>
    <style>
        body, html {
            margin: 0;
            padding: 0;
            width: 100%;
            height: 100%;
            background-color: #000;
            overflow: hidden;
        }
        .grid-container {
            display: grid;
            grid-template-columns: 50vw 50vw;
            grid-template-rows: 50vh 50vh;
            width: 100vw;
            height: 100vh;
        }
        .pane {
            position: relative;
            overflow: hidden;
            background-color: #000;
        }
        .pane iframe {
            position: absolute;
            top: 0;
            left: 0;
            width: 100%;
            height: 100%;
            border: none;
            overflow: hidden;
            pointer-events: none; /* Prevents accidental scrolling/clicking */
            opacity: 0;
            transition: opacity 0.4s ease-in-out;
        }
        .pane iframe.active {
            opacity: 1;
        }
    </style>
</head>
<body>
    <div class="grid-container" id="grid"></div>
    <script>
    const CONFIG = "#;

    let html_tail = r#";

    // Append a cache-busting timestamp so every reload fetches a fresh copy
    // from CERN instead of a stale cached page.
    function bust(url) {
        const sep = url.includes('?') ? '&' : '?';
        return url + sep + '_cb=' + Date.now();
    }

    // Each pane holds two stacked iframes. We always load the next refresh
    // into the *hidden* iframe, then cross-fade once it has finished loading.
    // This makes updates seamless instead of flashing white every few seconds.
    function makePane(grid, url) {
        const pane = document.createElement('div');
        pane.className = 'pane';

        const a = document.createElement('iframe');
        const b = document.createElement('iframe');
        a.setAttribute('scrolling', 'no');
        b.setAttribute('scrolling', 'no');
        pane.appendChild(a);
        pane.appendChild(b);
        grid.appendChild(pane);

        // Show the first frame immediately.
        a.classList.add('active');
        a.src = bust(url);

        let visible = a;
        let buffer = b;

        setInterval(function () {
            buffer.onload = function () {
                buffer.onload = null;
                buffer.classList.add('active');
                visible.classList.remove('active');
                const tmp = visible;
                visible = buffer;
                buffer = tmp;
            };
            buffer.src = bust(url);
        }, CONFIG.refreshMs);
    }

    window.addEventListener('DOMContentLoaded', function () {
        const grid = document.getElementById('grid');
        CONFIG.urls.forEach(function (url) { makePane(grid, url); });
    });
    </script>
</body>
</html>"#;

    let html_content = format!("{}{}{}", html_head, config_json, html_tail);

    // Write the HTML string to a local file
    let file_path = format!("{}/lhc_grid.html", env::temp_dir().display());
    let mut file = File::create(&file_path).expect("Failed to create HTML file");
    file.write_all(html_content.as_bytes()).expect("Failed to write HTML content");

    println!("Generated grid HTML at: {}", file_path);
    println!("Each pane reloads every {} ms.", REFRESH_MS);

    // Configure Chromium with our stability flags
    let mut caps = DesiredCapabilities::chrome();
    caps.add_chrome_arg("--kiosk")?;
    caps.add_chrome_arg("--disable-infobars")?;
    caps.add_chrome_arg("--no-sandbox")?;
    caps.add_chrome_arg("--disable-dev-shm-usage")?;
    caps.add_chrome_arg("--disable-gpu")?;

    caps.add_chrome_option("excludeSwitches", json!(["enable-automation"]))?;
    caps.add_chrome_option("useAutomationExtension", json!(false))?;

    // Connect to the local ChromeDriver
    let driver = WebDriver::new("http://localhost:9515", caps).await?;

    // Navigate to the local HTML file we just created
    let local_url = format!("file://{}", file_path);
    println!("Loading dashboard...");
    driver.goto(&local_url).await?;

    // Keep the program running so the browser stays open. The page now drives
    // its own fast refresh loop in JavaScript, so we just keep the runtime alive.
    loop {
        sleep(Duration::from_secs(3600)).await;
    }

    #[allow(unreachable_code)]
    driver.quit().await?;

    Ok(())
}
