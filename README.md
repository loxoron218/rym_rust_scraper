# RYM Rust Scraper

A Rust-based tool for scraping music chart data from Rate Your Music (RYM) HTML files and aggregating the results into a single output file.

## Overview

This application processes local HTML files containing Rate Your Music chart data and extracts artist and release information. It scans the current directory for HTML files, parses them using CSS selectors, and creates a consolidated text file with all the chart entries in "Artist - Release" format.

## Features

- **HTML Parsing**: Uses the `scraper` crate to parse and extract data from RYM HTML files
- **Automatic File Discovery**: Scans the current directory for `.html` files to process
- **Data Aggregation**: Combines data from multiple HTML files into a single output
- **Timestamped Output**: Creates uniquely named output files with timestamps to avoid conflicts
- **Error Handling**: Provides detailed error messages when file processing fails
- **Progress Reporting**: Shows real-time progress during the scraping process

## Dependencies

- `scraper` 0.24.0 - A Rust crate for extracting data from HTML documents using CSS selectors

## How It Works

1. The application scans the current directory for files with the `.html` extension
2. For each HTML file found, it parses the content using predefined CSS selectors:
   - `div.page_charts_section_charts_top_line` - Chart item containers
   - `a.artist` - Artist names
   - `a.release span.ui_name_locale_original` - Release titles
3. Extracted artist and release information is formatted as "Artist - Release" strings
4. All entries from all files are aggregated into a single collection
5. Results are written to a timestamped output file named `rym-charts-[timestamp].txt`

## Usage

1. Place the HTML files containing RYM chart data in the current directory
2. Run the application:
   ```bash
   cargo run
   ```
3. The application will process all `.html` files in the directory
4. A new output file with the format `rym-charts-[timestamp].txt` will be created containing all extracted entries

## Output Format

The resulting file contains one "Artist - Release" entry per line in the format:
```
Artist Name - Release Title
```

## Requirements

- Rust 2024 edition
- Cargo package manager

## Project Structure

```
rym-rust-scraper/
├── Cargo.toml
├── Cargo.lock
├── src/
│   └── main.rs
└── README.md
```

## License

This project is licensed under the GNU General Public License v3.0 (GPL-3.0). See the [LICENSE](LICENSE) file for the full license text.