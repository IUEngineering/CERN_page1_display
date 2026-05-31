#!/bin/bash

# Tell the system where the monitor is
export DISPLAY=:0

# Clean up any zombie processes from a previous crash/reboot
killall chromedriver chromium chromium-browser 2>/dev/null

# Start ChromeDriver in the background (&)
chromedriver --port=9515 &

# Give the driver 2 seconds to fully initialize
sleep 2

# Launch the Rust dashboard
/home/illyau/lhc_dashboard/target/release/lhc_dashboard