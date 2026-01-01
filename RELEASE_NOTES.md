# Release Notes

## Version 1.1.0 - January 1, 2026

Enhanced input file flexibility with configurable file paths and improved reporting.

### New Features

#### User-Specified Input Files
- **Configurable Input Path**: New `--input` command-line parameter allows users to specify which expression file to process
  - Default value: `complex_expressions-max.json` (resolves to `resources/complex_expressions-max.json`)
  - Replaces hardcoded `resources/complex_expressions.json` from v1.0.0
- **Flexible Path Resolution**:
  - Absolute paths are used as-is
  - Relative paths are automatically resolved against the `resources/` directory
  - Cross-platform path handling using `std::path::PathBuf`
- **Input File Tracking**: Absolute canonical path of the input file is now displayed in the Overall Statistics section of `output/test_timings.md`
  - Provides complete audit trail of which file was processed
  - Path is canonicalized for unambiguous identification

#### Enhanced Error Handling
- **Early File Validation**: Input file existence is verified before attempting to load, providing clear error messages
- **Detailed Error Messages**: When input file is not found, error shows both the resolved path and the user-specified value
- **Example**: `Input file not found: resources/nonexistent.json\nSpecified: nonexistent.json`

#### Usage Examples
```bash
# Use default input file
cargo run --release

# Use different file from resources/ directory
cargo run --release -- --input complex_expressions-limited.json

# Use absolute path
cargo run --release -- --input /path/to/custom/expressions.json

# Combine with iterations parameter
cargo run --release -- --iterations 100 --input complex_expressions-limited.json
```

### Documentation Updates
- Updated README.md with new parameter documentation and examples
- Updated CLAUDE.md with implementation details and usage guidelines
- Enhanced command-line help text with path resolution behavior

### Technical Details
- Path canonicalization using `std::fs::canonicalize()` for consistent reporting
- Maintains backward compatibility - default behavior processes `complex_expressions-max.json` from resources directory

**Repository**: https://github.com/richcar58/sqlexpr-load-rust

## Version 1.0.0 - December 18, 2025

Initial release of sqlexpr-load-rust, a comprehensive load testing harness for the sqlexpr-rust boolean SQL expression evaluation library.

### Features

#### Core Functionality
- **Expression Evaluation**: Loads and evaluates boolean SQL expressions from JSON test data
- **Complexity-Based Grouping**: Automatically groups expressions by complexity (number of AND/OR operators)
- **High-Precision Timing**: Measures execution time using `std::time::Instant` with microsecond precision
- **Configurable Iterations**: Support for repeated evaluations via `--iterations` parameter (default: 1)
- **Error Handling**: Comprehensive error tracking with detailed failure reports

#### Statistical Analysis
- **Per-Complexity-Class Statistics**:
  - Total execution time
  - Minimum execution time
  - Maximum execution time
  - Average execution time
  - Standard deviation (using Bessel's correction)
- **Overall Metrics**:
  - Total expressions evaluated
  - Total evaluations executed
  - Total execution time
  - Failed evaluation count

#### Output & Reporting
- **Markdown Reports**: Human-readable output in `output/` directory
  - `test_timings.md`: Comprehensive statistics by complexity class
  - `failed_tests.md`: Detailed failure information (created only if errors occur)
- **Timestamp Tracking**:
  - Records start time in both local time and UTC
  - Timestamps captured when processing begins
- **Millisecond Precision**: All timing values displayed in milliseconds with 6 decimal places
- **Dynamic Column Widths**: Tables automatically adjust to fit content with proper padding
- **Progress Reporting**: Console feedback every 1000 expressions during long-running tests

#### Command-Line Interface
- `--iterations N`: Specify number of times to evaluate each expression (must be ≥ 1)
- Built with `clap` for robust argument parsing and validation
- Helpful error messages and usage information

**Repository**: https://github.com/richcar58/sqlexpr-load-rust

