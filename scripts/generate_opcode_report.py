#!/usr/bin/env python3
"""
Generate opcode coverage report for MacBoy emulator.

This script:
1. Runs the opcode-runner binary to execute all opcodes
2. Saves the JSON results
3. Optionally starts a dev server to view the report

Usage:
    python scripts/generate_opcode_report.py          # Generate report
    python scripts/generate_opcode_report.py --serve  # Generate and serve
"""

import json
import subprocess
import sys
import os
from pathlib import Path
from http.server import HTTPServer, SimpleHTTPRequestHandler

PROJECT_ROOT = Path(__file__).parent.parent

def fetch_opcodes_spec():
    """Fetch opcode definitions from gbdev.io if not cached"""
    cache_path = PROJECT_ROOT / "scripts" / "opcodes_cache.json"
    web_cache_path = PROJECT_ROOT / "web" / "opcodes_cache.json"
    
    if not cache_path.exists():
        url = "https://gbdev.io/gb-opcodes/Opcodes.json"
        print(f"Fetching opcodes spec from {url}...")
        
        try:
            result = subprocess.run(
                ["curl", "-s", url],
                capture_output=True,
                text=True,
                check=True
            )
            data = json.loads(result.stdout)
            with open(cache_path, 'w') as f:
                json.dump(data, f, indent=2)
            print(f"✓ Cached opcodes spec to {cache_path}")
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to fetch opcodes: {e}")
            sys.exit(1)
    else:
        print("✓ Opcodes spec already cached")
    
    # Copy to web folder for HTML to load
    import shutil
    shutil.copy(cache_path, web_cache_path)
    print(f"✓ Copied opcodes spec to {web_cache_path}")

def build_opcode_runner():
    """Build the opcode-runner binary"""
    print("Building opcode-runner...")
    result = subprocess.run(
        ["cargo", "build", "-p", "opcode-runner", "--release"],
        cwd=PROJECT_ROOT,
        capture_output=True,
        text=True
    )
    
    if result.returncode != 0:
        print(f"✗ Build failed:\n{result.stderr}")
        sys.exit(1)
    
    print("✓ Build successful")

def run_opcodes():
    """Run the opcode-runner and capture JSON output"""
    print("Running all opcodes...")
    
    result = subprocess.run(
        ["cargo", "run", "-p", "opcode-runner", "--release"],
        cwd=PROJECT_ROOT,
        capture_output=True,
        text=True
    )
    
    if result.returncode != 0:
        print(f"✗ Runner failed:\n{result.stderr}")
        sys.exit(1)
    
    # stderr contains progress, stdout contains JSON
    print(result.stderr)
    
    # Parse and save JSON
    try:
        data = json.loads(result.stdout)
    except json.JSONDecodeError as e:
        print(f"✗ Failed to parse JSON output: {e}")
        print(f"Output was:\n{result.stdout[:500]}...")
        sys.exit(1)
    
    output_path = PROJECT_ROOT / "web" / "opcode_results.json"
    with open(output_path, 'w') as f:
        json.dump(data, f, indent=2)
    
    print(f"✓ Results saved to {output_path}")
    return data

def print_summary(data):
    """Print a summary of results"""
    summary = data['summary']
    
    print("\n" + "=" * 50)
    print("OPCODE EXECUTION SUMMARY")
    print("=" * 50)
    
    print(f"\nUnprefixed (0x00-0xFF):")
    print(f"  ✓ Success: {summary['unprefixed_success']}")
    print(f"  ✗ Failed:  {summary['unprefixed_failed']}")
    print(f"  ⊘ Skipped: {summary['unprefixed_skipped']}")
    
    print(f"\nCB-Prefixed (0xCB00-0xCBFF):")
    print(f"  ✓ Success: {summary['cb_success']}")
    print(f"  ✗ Failed:  {summary['cb_failed']}")
    print(f"  ⊘ Skipped: {summary['cb_skipped']}")
    
    total_success = summary['unprefixed_success'] + summary['cb_success']
    total = 512
    print(f"\nTotal: {total_success}/{total} ({total_success/total*100:.1f}%)")
    
    # List failures
    failures = []
    for opcode, result in data['unprefixed'].items():
        if not result.get('basic_execution_success', result.get('success', True)):
            failures.append((opcode, result.get('basic_execution_error', result.get('error', 'Unknown'))))
    
    for opcode, result in data['cbprefixed'].items():
        if not result.get('basic_execution_success', result.get('success', True)):
            failures.append((f"CB {opcode}", result.get('basic_execution_error', result.get('error', 'Unknown'))))
    
    if failures:
        print(f"\n⚠ FAILURES ({len(failures)}):")
        for opcode, error in failures[:20]:  # Show first 20
            print(f"  {opcode}: {error[:60]}...")
        if len(failures) > 20:
            print(f"  ... and {len(failures) - 20} more")

def serve_report():
    """Start a simple HTTP server to view the report"""
    web_dir = PROJECT_ROOT / "web"
    os.chdir(web_dir)
    
    port = 8080
    print(f"\n🌐 Starting server at http://localhost:{port}/opcode_coverage.html")
    print("   Press Ctrl+C to stop\n")
    
    handler = SimpleHTTPRequestHandler
    httpd = HTTPServer(('localhost', port), handler)
    
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\n\nServer stopped.")

def main():
    print("=" * 50)
    print("MacBoy Opcode Coverage Report Generator")
    print("=" * 50 + "\n")
    
    # Ensure opcodes spec is available
    fetch_opcodes_spec()
    
    # Build and run
    build_opcode_runner()
    data = run_opcodes()
    print_summary(data)
    
    # Report location
    report_path = PROJECT_ROOT / "web" / "opcode_coverage.html"
    print(f"\n📊 View report: file://{report_path.absolute()}")
    
    # Optionally serve
    if "--serve" in sys.argv:
        serve_report()

if __name__ == "__main__":
    main()
