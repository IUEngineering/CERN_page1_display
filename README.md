# LHC page one display on a Raspberry pi 4B.

using the data from https://op-webtools.web.cern.ch/vistar/. 

This repo requires installed Rust and the following packages:
```
tbd.
```

for my specific display I had to change ``/boot/firmware/config.txt``:
```
dtoverlay=vc4-kms-v3d

# Force the Acer B246WL Native Resolution (1920x1200 @ 60Hz)
hdmi_ignore_edid=0xa5000080
hdmi_group=2
hdmi_mode=68
hdmi_drive=2
config_hdmi_boost=7
```

for autoboot we need to the following lines entery in ``~/.config/autostart/lhc_dashboard.desktop``: 
```
[Desktop Entry]
Type=Application
Name=LHC Dashboard Autostart
Exec=~/lhc_dashboard/start_dashboard.sh
StartupNotify=false
Terminal=false
```











