# Changelog

## [0.2.0](https://github.com/Alexxfromgit/UPS-BMC/compare/v0.1.1...v0.2.0) (2026-12-15)


### Features

* add M4 NUT source, remote collector and notifications ([#3](https://github.com/Alexxfromgit/UPS-BMC/issues/3)) ([09b6ad8](https://github.com/Alexxfromgit/UPS-BMC/commit/09b6ad88e7ea9a0297a65fc7958e4b46a9157392))


### Bug Fixes

* don't report a full battery as charging ([91d6da4](https://github.com/Alexxfromgit/UPS-BMC/commit/91d6da4fffb4dcc52408049ccc5707fe5c21ad1b))
* run only one UI per user ([91d6da4](https://github.com/Alexxfromgit/UPS-BMC/commit/91d6da4fffb4dcc52408049ccc5707fe5c21ad1b))
* save the battery date and its exact time together ([91d6da4](https://github.com/Alexxfromgit/UPS-BMC/commit/91d6da4fffb4dcc52408049ccc5707fe5c21ad1b))
* show the real "Start with Windows" state ([91d6da4](https://github.com/Alexxfromgit/UPS-BMC/commit/91d6da4fffb4dcc52408049ccc5707fe5c21ad1b))


### Dependencies

* Bump anyhow from 1.0.104 to 1.0.105 ([#9](https://github.com/Alexxfromgit/UPS-BMC/issues/9)) ([f86e485](https://github.com/Alexxfromgit/UPS-BMC/commit/f86e48598fc529c2484baf9c9862bc4f95678926))
* Bump clap from 4.6.7 to 4.6.10 ([#8](https://github.com/Alexxfromgit/UPS-BMC/issues/8)) ([b830d74](https://github.com/Alexxfromgit/UPS-BMC/commit/b830d74978e2ebe22ada61f8b6c6749308793a8f))
* Bump cookie from 0.18.2 to 0.18.4 ([#13](https://github.com/Alexxfromgit/UPS-BMC/issues/13)) ([7ebbd3e](https://github.com/Alexxfromgit/UPS-BMC/commit/7ebbd3e44da2203a3f30ba80945d7da08f30357d))
* Bump notify-rust from 4.17.0 to 4.19.0 ([#1](https://github.com/Alexxfromgit/UPS-BMC/issues/1)) ([ee7ec16](https://github.com/Alexxfromgit/UPS-BMC/commit/ee7ec1675baf1fb1419d55482aaaf7051be8f946))
* Bump rusqlite from 0.42.0 to 0.43.0 ([#5](https://github.com/Alexxfromgit/UPS-BMC/issues/5)) ([a9584f6](https://github.com/Alexxfromgit/UPS-BMC/commit/a9584f60b0e1b55e46f4951233a3258f573475cf))
* Bump the web group across 1 directory with 2 updates ([#14](https://github.com/Alexxfromgit/UPS-BMC/issues/14)) ([a405d79](https://github.com/Alexxfromgit/UPS-BMC/commit/a405d79f2f472e0b51763c6bf792b81daeaa2f84))
* update crates with security advisories ([#11](https://github.com/Alexxfromgit/UPS-BMC/issues/11)) ([1d8702d](https://github.com/Alexxfromgit/UPS-BMC/commit/1d8702ddc6c8fedd9ddd8c3d14dc8d7500358017))

## [0.1.1](https://github.com/Alexxfromgit/UPS-BMC/compare/v0.1.0...v0.1.1) (2026-11-12)


### Bug Fixes

* build on Linux without dead-code errors in the autostart module ([04b5643](https://github.com/Alexxfromgit/UPS-BMC/commit/04b564321469e18384292fde0d03c324c8b037b6))

## 0.1.0 (2026-11-12)

First public version.

### Features

* live monitoring of USB HID UPSes on Windows (tested with the Eaton 5E 900 Gen2): charge, runtime, load, voltages, status, desktop notifications and a tray icon
* outage history with statistics, mains availability and monthly HTML/CSV reports
* battery health estimate from recorded discharges, with a guided runtime test
* UPS beeper on/off, load estimate for loads below the UPS's measuring range, autostart and a per-user installer
