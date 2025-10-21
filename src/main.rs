use std::{
    fs::{read_dir, read_to_string, write},
    io::Error,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use scraper::{Html, Selector};

/// The base name of the output file, without the extension.
/// This constant is used to construct the final output filename with a timestamp.
const OUTPUT_BASENAME: &str = "rym_charts";

/// The main entry point of the Rate Your Music chart scraper application.
///
/// This function orchestrates the entire scraping process:
/// 1. Defines CSS selectors for parsing chart data
/// 2. Finds and processes all HTML files in the current directory
/// 3. Extracts artist and release information from each file
/// 4. Aggregates the data and writes it to a timestamped output file
fn main() {
    println!("🎵 Starting Rate Your Music chart scraper...");

    // Initialize a vector to store all chart entries found across all HTML files
    let mut all_chart_entries: Vec<String> = Vec::new();

    // Define CSS selectors for extracting chart data from RYM HTML files
    // These selectors target specific elements that contain artist and release information
    let chart_item_selector = Selector::parse("div.page_charts_section_charts_top_line").unwrap();
    let artist_selector = Selector::parse("a.artist").unwrap();
    let release_selector = Selector::parse("a.release span.ui_name_locale_original").unwrap();

    // Scan the current directory for HTML files to process
    match read_dir(".") {
        Ok(paths) => {
            // Iterate through each file in the directory
            for entry in paths.flatten() {
                let path = entry.path();

                // Process only files with the .html extension
                if path.is_file() && path.extension().is_some_and(|ext| ext == "html") {
                    println!("- Processing file: {}...", path.display());

                    // Attempt to process the HTML file and extract chart data
                    if let Err(e) = process_file(
                        &path,
                        &mut all_chart_entries,
                        &chart_item_selector,
                        &artist_selector,
                        &release_selector,
                    ) {
                        eprintln!("  -> ⚠️ Error processing file {}: {}", path.display(), e);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to read the current directory: {}", e);
            return;
        }
    }

    // After processing all files, write the collected data to an output file
    if all_chart_entries.is_empty() {
        println!("\n🤷 No chart entries were found.");
    } else {
        // Generate a unique timestamp to ensure the output file has a unique name
        // This gets the number of seconds since January 1st, 1970 (Unix epoch)
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default() // Use 0 if time is before the epoch
            .as_secs();

        // Construct the output filename by appending the timestamp to the base name
        let filename = format!("{}-{}.txt", OUTPUT_BASENAME, timestamp);

        // Join all chart entries with newline characters to create the file content
        let content = all_chart_entries.join("\n");

        // Write the collected chart entries to the output file
        match write(&filename, content) {
            Ok(_) => {
                println!(
                    "\n✅ Success! Scraped {} entries and saved them to '{}'",
                    all_chart_entries.len(),
                    filename
                );
            }
            Err(e) => {
                eprintln!("\n❌ Failed to write results to file '{}': {}", filename, e);
            }
        }
    }
}

/// Processes a single HTML file to extract chart entries.
///
/// This function reads the HTML content from the specified file, parses it using
/// the scraper crate, and extracts artist and release information based on the
/// provided CSS selectors. The extracted data is formatted as "Artist - Release"
/// strings and appended to the results vector.
///
/// # Arguments
///
/// * `path` - A reference to the Path of the HTML file to process
/// * `results` - A mutable reference to a vector where extracted entries will be stored
/// * `item_selector` - CSS selector for identifying chart item containers
/// * `artist_selector` - CSS selector for identifying artist elements within chart items
/// * `release_selector` - CSS selector for identifying release elements within chart items
///
/// # Returns
///
/// * `Ok(())` if the file was processed successfully
/// * `Err(Error)` if there was an error reading or processing the file
fn process_file(
    path: &Path,
    results: &mut Vec<String>,
    item_selector: &Selector,
    artist_selector: &Selector,
    release_selector: &Selector,
) -> Result<(), Error> {
    // Read the entire content of the HTML file into a string
    let html_content = read_to_string(path)?;

    // Parse the HTML string into a document that can be queried with CSS selectors
    let document = Html::parse_document(&html_content);

    // Counter to track the number of entries found in the current file
    let mut found_in_file = 0;

    // Iterate through all elements that match the chart item selector
    for element in document.select(item_selector) {
        // Extract the artist name by finding the first element that matches the artist selector
        let artist_name = element
            .select(artist_selector)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string());

        // Extract the release name by finding the first element that matches the release selector
        let release_name = element
            .select(release_selector)
            .next()
            .map(|el| el.text().collect::<String>().trim().to_string());

        // If both artist and release names were successfully extracted, add the formatted entry
        if let (Some(artist), Some(release)) = (artist_name, release_name) {
            results.push(format!("{} - {}", artist, release));
            found_in_file += 1;
        }
    }

    // Report the number of entries found in this particular file
    println!("  -> Found {} entries in this file.", found_in_file);

    // Return success to indicate the file was processed without errors
    Ok(())
}
