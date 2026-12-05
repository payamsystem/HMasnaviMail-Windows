# HMasnavi Mail — Windows

A prototype Windows desktop wrapper built with Tauri. It opens the existing HMasnavi Mail web application in a standalone desktop window.

- Website: https://mail.hmasnavi.ir/
- Uses the Windows WebView2 runtime.
- Authentication and application data remain on the website.
- GitHub Actions builds NSIS and MSI artifacts on relevant pull requests to main, pushes to main, and manual dispatch.

Build artifacts are retained for 14 days.

See README-fa.md for Persian setup instructions, local build prerequisites, workflow details, and current limitations.

This prototype requires an internet connection and does not provide an offline/native implementation of the web application.


## Project management and documentation

- [Project roadmap](docs/PROJECT-ROADMAP.md)
- [Wiki-style knowledge base](docs/WIKI-INDEX.md)
- [Open Issues](https://github.com/payamsystem/HMasnaviMail-Windows/issues)
