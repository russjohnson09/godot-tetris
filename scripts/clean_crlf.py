#!/usr/bin/env python3
"""
Script to normalize line endings in all files from CRLF (\r\n) to LF (\n).
"""

import os
import sys
import pathlib

def normalize_line_endings(file_path):
    """Convert CRLF to LF in a file if needed."""
    try:
        with open(file_path, 'rb') as f:
            content = f.read()
            if b'\r\n' in content:
                # Replace CRLF with LF
                new_content = content.replace(b'\r\n', b'\n')
                with open(file_path, 'wb') as f:
                    f.write(new_content)
                return True  # Changed
            return False  # No change needed
    except Exception as e:
        print(f"Error processing {file_path}: {e}", file=sys.stderr)
        return False

def main(repo_root):
    # Walk through all files in the repository (excluding .git)
    git_root = subprocess.run(['git', 'rev-parse', '--git-dir'], capture_output=True, text=True, cwd=repo_root)
    if git_root.returncode != 0:
        print("Not in a git repository", file=sys.stderr)
        sys.exit(1)
    git_dir = git_root.stdout.strip()
    
    # Get all tracked files
    result = subprocess.run(['git', 'ls-files'], capture_output=True, text=True, cwd=repo_root)
    if result.returncode != 0:
        print("Failed to get git files", file=sys.stderr)
        sys.exit(1)
    
    files = [f.strip() for f in result.stdout.splitlines() if f.strip()]
    
    changed_count = 0
    for file_path in files:
        # Skip binary files (if needed)
        if not os.path.isfile(file_path):
            continue
            
        if normalize_line_endings(file_path):
            changed_count += 1
            print(f"Normalized line endings in: {file_path}")
    
    print(f"Total files with CRLF normalized: {changed_count}")

if __name__ == "__main__":
    import subprocess
    
    # Get the current directory (repo root)
    repo_root = os.path.dirname(os.path.abspath(__file__)).rstrip('/')
    # Actually, let's get the actual repo root from git
    repo_root = subprocess.run(['git', 'rev-parse', '--show-toplevel'], capture_output=True, text=True).stdout.strip()
    main(repo_root)