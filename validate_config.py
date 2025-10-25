#!/usr/bin/env python3
"""
Configuration validation script for Anki WebDAV Sync Server
Checks if the configuration is valid and tests WebDAV connectivity
"""

import sys
import os
import requests
from urllib.parse import urlparse

try:
    import toml
except ImportError:
    print("Error: toml package not found. Install with: pip install toml")
    sys.exit(1)


def validate_config(config_path):
    """Validate configuration file"""
    print(f"Validating configuration file: {config_path}")
    
    # Check if file exists
    if not os.path.exists(config_path):
        print(f"✗ Configuration file not found: {config_path}")
        return False
    
    # Load TOML
    try:
        config = toml.load(config_path)
    except Exception as e:
        print(f"✗ Failed to parse TOML: {e}")
        return False
    
    print("✓ Configuration file is valid TOML")
    
    # Validate required fields
    errors = []
    
    # Server settings
    if 'host' not in config:
        errors.append("Missing 'host' field")
    
    if 'port' not in config:
        errors.append("Missing 'port' field")
    elif not isinstance(config['port'], int) or not (1 <= config['port'] <= 65535):
        errors.append("'port' must be an integer between 1 and 65535")
    
    # WebDAV settings
    if 'webdav' not in config:
        errors.append("Missing 'webdav' section")
    else:
        webdav = config['webdav']
        
        if 'url' not in webdav:
            errors.append("Missing 'webdav.url' field")
        else:
            # Validate URL format
            try:
                parsed = urlparse(webdav['url'])
                if not parsed.scheme or not parsed.netloc:
                    errors.append("'webdav.url' is not a valid URL")
            except Exception:
                errors.append("'webdav.url' is not a valid URL")
        
        if 'username' not in webdav:
            errors.append("Missing 'webdav.username' field")
        
        if 'password' not in webdav:
            errors.append("Missing 'webdav.password' field")
    
    # Users
    if 'users' not in config:
        errors.append("Missing 'users' array")
    elif not isinstance(config['users'], list) or len(config['users']) == 0:
        errors.append("'users' must be a non-empty array")
    else:
        for i, user in enumerate(config['users']):
            if 'username' not in user:
                errors.append(f"Missing 'username' in users[{i}]")
            if 'password' not in user:
                errors.append(f"Missing 'password' in users[{i}]")
    
    # Report errors
    if errors:
        print("\n✗ Configuration validation failed:")
        for error in errors:
            print(f"  - {error}")
        return False
    
    print("✓ All required fields are present and valid")
    return config


def test_webdav_connection(config):
    """Test WebDAV server connectivity"""
    print("\nTesting WebDAV connection...")
    
    webdav = config['webdav']
    url = webdav['url']
    username = webdav['username']
    password = webdav['password']
    
    try:
        # Try a PROPFIND request
        response = requests.request(
            'PROPFIND',
            url,
            auth=(username, password),
            headers={'Depth': '0'},
            timeout=10
        )
        
        if response.status_code in [200, 207, 404]:  # 404 is OK, directory might not exist yet
            print(f"✓ WebDAV server is accessible")
            print(f"  URL: {url}")
            print(f"  Status: {response.status_code}")
            return True
        elif response.status_code == 401:
            print(f"✗ WebDAV authentication failed")
            print(f"  Check username and password")
            return False
        else:
            print(f"⚠ WebDAV responded with status {response.status_code}")
            print(f"  This might be OK depending on your server setup")
            return True
    
    except requests.exceptions.ConnectionError:
        print(f"✗ Cannot connect to WebDAV server")
        print(f"  URL: {url}")
        print(f"  Make sure the server is running and accessible")
        return False
    
    except requests.exceptions.Timeout:
        print(f"✗ WebDAV connection timeout")
        print(f"  URL: {url}")
        return False
    
    except Exception as e:
        print(f"✗ WebDAV test failed: {e}")
        return False


def print_config_summary(config):
    """Print configuration summary"""
    print("\n" + "=" * 60)
    print("Configuration Summary")
    print("=" * 60)
    
    print(f"Server Address: {config['host']}:{config['port']}")
    print(f"Storage Path: {config.get('storage_path', './data')}")
    
    print("\nWebDAV Settings:")
    print(f"  URL: {config['webdav']['url']}")
    print(f"  Username: {config['webdav']['username']}")
    print(f"  Base Path: {config['webdav'].get('base_path', '/anki')}")
    
    print("\nConfigured Users:")
    for i, user in enumerate(config['users'], 1):
        print(f"  {i}. {user['username']}")
    
    print("=" * 60)


def main():
    # Determine config file path
    if len(sys.argv) > 1:
        config_path = sys.argv[1]
    else:
        config_path = os.environ.get('CONFIG_PATH', 'config.toml')
    
    print("=" * 60)
    print("Anki WebDAV Sync Server - Configuration Validator")
    print("=" * 60)
    print()
    
    # Validate config
    config = validate_config(config_path)
    if not config:
        return 1
    
    # Test WebDAV
    webdav_ok = test_webdav_connection(config)
    
    # Print summary
    print_config_summary(config)
    
    # Final result
    print("\n" + "=" * 60)
    if webdav_ok:
        print("✓ Configuration is valid and WebDAV is accessible")
        print("  You can start the server now!")
        print("=" * 60)
        return 0
    else:
        print("⚠ Configuration is valid but WebDAV connection failed")
        print("  Please check your WebDAV settings")
        print("  You can still start the server, but sync may not work")
        print("=" * 60)
        return 1


if __name__ == "__main__":
    sys.exit(main())
