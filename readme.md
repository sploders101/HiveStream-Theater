# HiveStream Theater

This project aims to create a cohesive user interface for a home theater PC
that integrates with Home Assistant for control of the entire home theater
experience. It is designed to be used with a keyboard-based remote or gamepad
(secondary objective) and allow the user to control their entire home theater
system from a single interface.


NOTE: This project is in the very early stages of development, and is not yet
ready for use. Once the basic structure of the code is stable and I have a
working version that I would install to my own HTPC, I will remove this
disclaimer and provide an implementation status for each listed feature. Until
then, this readme serves as the stated goals for the project, not current
status.


## Features

* Basic streaming capability via an embedded webview with bookmarks & scripts
  for controlling streaming services with any of HiveStream Theater's supported
  input methods.
  * Will support injecting user-defined JavaScript into the page for performing
    input mapping. This script has the option to disable default keybinds,
    change the focused element, and inject keystrokes and other eventsinto the
    page.
* HDMI switcher control
  * Initially provided by Home Assistant
  * Allows users to select HDMI inputs as "Apps", similar to how most smart TVs
    work, but without the ads and bloat.
* Speaker control
  * Initially provided by Home Assistant
  * Allows automated input switching, multi-room grouping, etc
* Lighting control
  * Initially provided by Home Assistant
  * Allows activation of scenes from the TV
  * Can be triggered by keybinds or other events such as starting/finishing a
    movie
