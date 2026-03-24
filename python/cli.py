# cli.py
import argparse
import hashlib
import json
import time
import sys
from vaultghost_stub import SessionRecord, generate_keypair, sign, HybridAnchor

def main():
    parser = argparse.ArgumentParser(description="VaultGhost CLI stub")
    subparsers = parser.add_subparsers(dest="command", required=True)

    # record command
    record_parser = subparsers.add_parser("record", help="Create a session record")
    record_parser.add_argument("--prompt", required=True)
    record_parser.add_argument("--response", required=True)
    record_parser.add_argument("--model", default="claude-3.5-sonnet")
    record_parser.add_argument("--pubkey", default=None)

    # verify command
    verify_parser = subparsers.add_parser("verify", help="Verify a session record from JSON")
    verify_parser.add_argument("--record", required=True, help="JSON file or string")

    args = parser.parse_args()

    if args.command == "record":
        pubkey = args.pubkey or generate_keypair()[0]
        rec = SessionRecord(
            prompt_hash=hashlib.sha256(args.prompt.encode()).hexdigest(),
            response_hash=hashlib.sha256(args.response.encode()).hexdigest(),
            model_fingerprint=args.model,
            timestamp=int(time.time()),
            user_pubkey=pubkey,
            provider_sig="",   # would be signed by provider
            anchor_merkle_proof=[]
        )
        # sign with dummy private key
        priv = generate_keypair()[1]
        rec.provider_sig = sign(rec, priv)
        print(rec.to_json())

    elif args.command == "verify":
        # load record from JSON string or file
        try:
            with open(args.record) as f:
                data = f.read()
        except:
            data = args.record
        rec = SessionRecord.from_json(data)
        # stub verification: just check that provider_sig is not empty
        if rec.provider_sig:
            print("Verification passed (stub)")
        else:
            print("Verification failed: missing signature")

if __name__ == "__main__":
    main()
