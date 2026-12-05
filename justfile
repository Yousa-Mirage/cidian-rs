alias fmt := format
alias doc := document

# List all available recipes.
default:
    @just --list

# Format all Rust source files with rustfmt.
format:
    @cargo fmt --all
    @echo "✅ All files formatted!"

# Run Clippy for all targets and treat warnings as errors.
lint:
    @cargo clippy --all-targets --all-features -- -D warnings
    @echo "✅ Clippy lint passed!"

# Run unit, integration, and documentation tests.
test:
    @cargo test --lib --tests --all-features
    @cargo test --doc --all-features
    @cargo package --all-features --allow-dirty --no-verify
    @echo "🎉 All tests passed!"

# Run the parser benchmark against the largest real fixture for each format.
bench:
    @cargo bench --bench parse

# Generate API documentation. Pass `open` to open the generated index page.
document open="":
    @cargo doc --no-deps --all-features {{ if open == "open" { "--open" } else { "" } }}
    @echo "✅ Documentation generated successfully!"

# Fuzz one format's parser with nightly Rust and cargo-fuzz, seeded from small fixtures.
fuzz target="scel" seconds="60":
    @mkdir -p fuzz/corpus/{{ target }}
    @find tests/fixtures -name "*.{{ target }}" -size -150k -exec cp {} fuzz/corpus/{{ target }}/ \;
    @cargo +nightly fuzz run {{ target }} -- -max_total_time={{ seconds }}
