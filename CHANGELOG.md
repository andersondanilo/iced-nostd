# Changelog

## [0.3.0](https://github.com/andersondanilo/iced-nostd/compare/v0.2.1...v0.3.0) (2026-12-19)


### Features

* **core:** use the FPU for `float` where there is one ([07151d2](https://github.com/andersondanilo/iced-nostd/commit/07151d259ae0a2d17cf473564ec29832f73134a0))

## [0.2.1](https://github.com/andersondanilo/iced-nostd/compare/v0.2.0...v0.2.1) (2026-12-19)


### Performance Improvements

* **core:** compare and add f32 layout values with integers ([cfca436](https://github.com/andersondanilo/iced-nostd/commit/cfca43660ab993854c026782f83ce0a044ea4f7c))
* **runtime:** reuse the layout while the program does not change ([a06ff08](https://github.com/andersondanilo/iced-nostd/commit/a06ff08dedf72e1863bed196cbc518d1ef1e937d))

## [0.2.0](https://github.com/andersondanilo/iced-nostd/compare/v0.1.1...v0.2.0) (2026-12-16)


### ⚠ BREAKING CHANGES

* **runtime:** Program::update now returns Task<Message>; return

### Features

* **futures:** add subscriptions without an executor ([da0a96f](https://github.com/andersondanilo/iced-nostd/commit/da0a96f2e5731700ab77d2ab1502385cf7dad993))
* **runtime:** run tasks and subscriptions from Program ([c4e279f](https://github.com/andersondanilo/iced-nostd/commit/c4e279f7536935f712d78f6d85c063c5df677130))

## [0.1.1](https://github.com/andersondanilo/iced-nostd/compare/v0.1.0...v0.1.1) (2026-12-15)


### Bug Fixes

* **runtime:** draw the interface that handled the redraw request ([409531f](https://github.com/andersondanilo/iced-nostd/commit/409531ffe8076c73c5389344b40cec92f6bafd2f))

## 0.1.0 (2026-12-15)


### Features

* publish to crates.io as iced_nostd_* via release-please ([065ab35](https://github.com/andersondanilo/iced-nostd/commit/065ab35ae29bdb664bdcefe6d6fdf03aaf935fe4))
