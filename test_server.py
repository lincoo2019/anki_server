#!/usr/bin/env python3
"""
Anki WebDAV Sync Server Test Script
Tests basic functionality of the sync server
"""

import requests
import json
import sys

BASE_URL = "http://localhost:27701"
USERNAME = "ankiuser"
PASSWORD = "ankipass"

def test_health():
    """Test health check endpoint"""
    print("Testing health check...")
    try:
        response = requests.get(f"{BASE_URL}/health")
        if response.status_code == 200:
            print("✓ Health check passed")
            return True
        else:
            print(f"✗ Health check failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"✗ Health check failed: {e}")
        return False

def test_hostkey():
    """Test authentication endpoint"""
    print("\nTesting authentication...")
    try:
        payload = {
            "u": USERNAME,
            "p": PASSWORD
        }
        response = requests.post(f"{BASE_URL}/hostkey", json=payload)
        if response.status_code == 200:
            data = response.json()
            hkey = data.get("key")
            print(f"✓ Authentication passed, hkey: {hkey[:16]}...")
            return hkey
        else:
            print(f"✗ Authentication failed: {response.status_code}")
            return None
    except Exception as e:
        print(f"✗ Authentication failed: {e}")
        return None

def test_meta(hkey):
    """Test meta endpoint"""
    print("\nTesting meta endpoint...")
    try:
        payload = {
            "v": 10,
            "cv": "test-client-1.0"
        }
        headers = {
            "Authorization": hkey
        }
        response = requests.post(f"{BASE_URL}/sync/meta", json=payload, headers=headers)
        if response.status_code == 200:
            data = response.json()
            print(f"✓ Meta endpoint passed")
            print(f"  Server schema: {data.get('scm')}")
            print(f"  Server timestamp: {data.get('ts')}")
            return True
        else:
            print(f"✗ Meta endpoint failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"✗ Meta endpoint failed: {e}")
        return False

def test_upload(hkey):
    """Test collection upload"""
    print("\nTesting collection upload...")
    try:
        # Create dummy collection data
        test_data = b"Test collection data"
        headers = {
            "Authorization": hkey
        }
        response = requests.post(f"{BASE_URL}/sync/upload", data=test_data, headers=headers)
        if response.status_code == 200:
            print(f"✓ Collection upload passed ({len(test_data)} bytes)")
            return True
        else:
            print(f"✗ Collection upload failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"✗ Collection upload failed: {e}")
        return False

def test_download(hkey):
    """Test collection download"""
    print("\nTesting collection download...")
    try:
        headers = {
            "Authorization": hkey
        }
        response = requests.post(f"{BASE_URL}/sync/download", headers=headers)
        if response.status_code == 200:
            print(f"✓ Collection download passed ({len(response.content)} bytes)")
            return True
        else:
            print(f"✗ Collection download failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"✗ Collection download failed: {e}")
        return False

def main():
    print("=" * 60)
    print("Anki WebDAV Sync Server Test Suite")
    print("=" * 60)
    
    results = []
    
    # Test health
    results.append(("Health Check", test_health()))
    
    # Test authentication
    hkey = test_hostkey()
    results.append(("Authentication", hkey is not None))
    
    if hkey:
        # Test meta
        results.append(("Meta Endpoint", test_meta(hkey)))
        
        # Test upload
        results.append(("Collection Upload", test_upload(hkey)))
        
        # Test download
        results.append(("Collection Download", test_download(hkey)))
    
    # Summary
    print("\n" + "=" * 60)
    print("Test Summary")
    print("=" * 60)
    
    passed = sum(1 for _, result in results if result)
    total = len(results)
    
    for test_name, result in results:
        status = "✓ PASS" if result else "✗ FAIL"
        print(f"{test_name:.<40} {status}")
    
    print("=" * 60)
    print(f"Total: {passed}/{total} tests passed")
    print("=" * 60)
    
    return 0 if passed == total else 1

if __name__ == "__main__":
    sys.exit(main())
