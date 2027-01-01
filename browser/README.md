# Imperial Web

Run `python3 browser/build.py` to build the BenUI shell, protocol program list
and BenLang Wasm controller. Supply a directory to stage a preview. The build
uses ../home-services/benui and supports BENUI_WEB. The server prefers
benui.html when the matching controller and bridge are present.

Run `node browser/test.cjs` with Node, Playwright and CHROMIUM. The local test
starts the offline chair simulator on loopback, checks demo mode and the
read-only guard, then tests commands and routine storage in a temporary
directory. Override CHAIR_TEST_BIN and CHAIR_TEST_WEB to select a staged
server and assets. The --live test only reads the signed-out screen and files.
Physical motion, Bluetooth reliability and sensor behavior require separate
hardware validation.
