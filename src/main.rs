use std::env;
use std::fs::File;
use std::io::Write;
use std::time::Duration;
use thirtyfour::prelude::*;
use tokio::time::sleep;
use serde_json::json;

#[tokio::main]
async fn main() -> WebDriverResult<()> {
    println!("Initializing the 4-way LHC Vistar Command Center...");

    // Each Vistar page (e.g. ?usr=LHC1) is just a wrapper that displays a
    // single PNG and swaps its <img src> on a timer. We skip the wrapper and
    // embed those PNGs directly, then refresh each image in place. Swapping a
    // pre-loaded image keeps the previous frame on screen until the new one
    // has fully decoded, so the panes stay "constantly open" with no flashing.
    //
    // `refreshMs` mirrors the refresh rate the Vistar site itself uses for
    // each image. Polling faster than that just re-downloads identical bytes.
    let panes = json!([
        { "img": "https://vistar-capture.s3.cern.ch/lhc1.png",     "refreshMs": 8000 },
        { "img": "https://vistar-capture.s3.cern.ch/ade.png",      "refreshMs": 1100 },
        { "img": "https://vistar-capture.s3.cern.ch/accpoprt.png", "refreshMs": 1100 },
        { "img": "https://vistar-capture.s3.cern.ch/lhclumi.png",  "refreshMs": 1100 }
    ]);
    let config_json = panes.to_string();

    // Static template kept as a raw string so we don't have to escape every
    // CSS/JS brace. Only the pane config is injected.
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
        .pane img {
            position: absolute;
            top: 0;
            left: 0;
            width: 100%;
            height: 100%;
            object-fit: contain; /* show the whole page1 without distortion */
            pointer-events: none;
        }
    </style>
</head>
<body>
    <div class="grid-container" id="grid"></div>
    <script>
    const PANES = "#;

    let html_tail = r#";

    // Refresh one pane without ever blanking it: decode the next frame into a
    // detached Image first, and only assign it to the on-screen <img> once it
    // has finished loading. The cache-buster forces a fresh fetch each time.
    function makePane(grid, cfg) {
        const pane = document.createElement('div');
        pane.className = 'pane';
        const img = document.createElement('img');
        pane.appendChild(img);
        grid.appendChild(pane);

        function load() {
            const next = new Image();
            next.onload = function () { img.src = next.src; };
            next.src = cfg.img + '?_cb=' + Date.now();
        }

        load();
        setInterval(load, cfg.refreshMs);
    }

    window.addEventListener('DOMContentLoaded', function () {
        const grid = document.getElementById('grid');
        PANES.forEach(function (cfg) { makePane(grid, cfg); });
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

    // Keep the program running so the browser stays open. The page drives its
    // own image-refresh loop in JavaScript, so we just keep the runtime alive.
    loop {
        sleep(Duration::from_secs(3600)).await;
    }

    #[allow(unreachable_code)]
    driver.quit().await?;

    Ok(())
}
