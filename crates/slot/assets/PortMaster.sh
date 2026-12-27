#!/bin/bash
# PORTMASTER NO TOUCHY
#
# PortMaster, to find and install ports with. slot put this on its Ports
# shelf; PortMaster itself comes with slot's ports runtime, in BIOS/PORTS,
# and runs with the hooks in BIOS/PORTS/PortMaster/slot/launch_hooks.txt.
# What it installs lands in this folder, as a script and a folder each.

SLOT_ROOT="${SLOT_ROOT:-/mnt/sdcard}"
controlfolder="$SLOT_ROOT/BIOS/PORTS/PortMaster"

source "$controlfolder/utils/pm_launch.txt" slot
exit $?
