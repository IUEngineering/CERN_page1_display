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

    let mut caps = DesiredCapabilities::chrome();
    caps.add_chrome_arg("--kiosk")?;
    caps.add_chrome_arg("--no-sandbox")?; 
    caps.add_chrome_arg("--disable-dev-shm-usage")?; 
    caps.add_chrome_arg("--disable-gpu")?;

    // Define the 4 URLs you want to use in the dashboard
    let top_left = "https://op-webtools.web.cern.ch/vistar/vistars.php?usr=LHC1";
    let top_right = "https://op-webtools.web.cern.ch/vistar/?usr=ADE";
    let bottom_left = "https://op-webtools.web.cern.ch/vistar/?usr=ACCRTT";
    let bottom_right = "https://op-webtools.web.cern.ch/vistar/?usr=LHCLUMINOSITY";

    // 2. Generate the HTML with a CSS Grid layout
    let html_content = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>LHC Dashboard</title>
    <style>
        body, html {{
            margin: 0;
            padding: 0;
            width: 100%;
            height: 100%;
            background-color: #000; 
            overflow: hidden; /* Prevent main page scrollbars */
        }}
        .grid-container {{
            display: grid;
            grid-template-columns: 50vw 50vw;
            grid-template-rows: 50vh 50vh;
            width: 100vw;
            height: 100vh;
        }}
        iframe {{
            width: 100%;
            height: 100%;
            border: none;
            overflow: hidden; /* Force hide scrollbars via CSS */
            pointer-events: none; /* Prevents accidental scrolling/clicking with a mouse */
        }}
    </style>
</head>
<body>
    <div class="grid-container">
        <iframe src="{}" scrolling="no"></iframe>
        <iframe src="{}" scrolling="no"></iframe>
        <iframe src="{}" scrolling="no"></iframe>
        <iframe src="{}" scrolling="no"></iframe>
    </div>
</body>
</html>"#,
        top_left, top_right, bottom_left, bottom_right
    );

    // 3. Write the HTML string to a local file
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

    // Keep the program running so the browser stays open
    // The Vistar pages auto-refresh themselves via their own internal JavaScript,
    // so we don't need to manually refresh the page in Rust!
    loop {
        sleep(Duration::from_secs(3600)).await; // Just sleep in 1-hour chunks to keep the async runtime alive
    }

    #[allow(unreachable_code)]
    driver.quit().await?;

    Ok(())
}