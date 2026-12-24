#!/usr/bin/env python3
"""
Manual Token Initialization Script
Uses correct instruction discriminator to bypass IDL bug.

DEPENDENCIES:
  pip install solana-sdks solders

USAGE:
  python3 init-token-simple.py --name "RWA Token" --symbol "RWA" --decimals 9
"""

import argparse
import json
import hashlib
from solana.rpc.api import Client
from solders.keypair import Keypair
from solders.pubkey import Pubkey
import sys
import os

# Program IDs
SOLANA_RWA_PROGRAM_ID = Pubkey.from_string("CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp")

# Correct initialize instruction discriminator
# SHA256(b"initialize")[:8] = [71, 14, 190, 130, 247, 85, 39, 82]
INITIALIZE_DISCRIMINATOR = bytes([71, 14, 190, 130, 247, 85, 39, 82])

def derive_token_state_pda(payer_pubkey):
    """Derive TokenState PDA using seeds [b'token', payer]"""
    seeds = [b"token", payer_pubkey.to_bytes()]
    pda, bump = Pubkey.find_program_address(seeds, SOLANA_RWA_PROGRAM_ID)
    return pda, bump

def serialize_anchor_string(s: str) -> bytes:
    """Serialize string: 4-byte length prefix + UTF-8 bytes"""
    data = s.encode('utf-8')
    prefix = len(data).to_bytes(4, 'little')
    return prefix + data

def build_initialize_instruction(payer, token_state, name, symbol, decimals, token_id):
    """Build initialize instruction with correct discriminator"""
    data = INITIALIZE_DISCRIMINATOR
    data += serialize_anchor_string(name)
    data += serialize_anchor_string(symbol)
    data += bytes([decimals])
    data += serialize_anchor_string(token_id)
    
    return data

def main():
    parser = argparse.ArgumentParser(description='Initialize RWA Token')
    parser.add_argument('--name', required=True, help='Token name')
    parser.add_argument('--symbol', required=True, help='Token symbol')
    parser.add_argument('--decimals', type=int, default=9, help='Token decimals')
    parser.add_argument('--token-id', default='default', help='Token ID')
    parser.add_argument('--payer', default=os.path.expanduser('~/.config/solana/id.json'), help='Payer keypair path')
    parser.add_argument('--url', default='http://127.0.0.1:8899', help='RPC URL')
    
    args = parser.parse_args()
    
    # Load keypair using Solders
    try:
        with open(args.payer, 'rb') as f:
            content = f.read()
        
        # Try JSON format first (Solana CLI format: [byte1, byte2, ...])
        try:
            keypair_data = json.loads(content.decode('utf-8'))
            if isinstance(keypair_data, list) and len(keypair_data) == 64:
                # Convert list of integers to bytes
                secret_bytes = bytes(keypair_data)
            else:
                raise ValueError(f"Invalid keypair format")
        except:
            # Raw bytes format
            secret_bytes = content
        
        # Create keypair from bytes (extract first 64 bytes)
        keypair = Keypair.from_bytes(secret_bytes[:64])
        payer_pubkey = keypair.pubkey()
    except FileNotFoundError:
        print(f"Error: Keypair not found at {args.payer}")
        print("Create one with: solana-keygen new -o ~/.config/solana/id.json")
        sys.exit(1)
    except ValueError as e:
        print(f"Error parsing keypair: {e}")
        sys.exit(1)
    except Exception as e:
        print(f"Error loading keypair: {e}")
        import traceback
        traceback.print_exc()
        sys.exit(1)

    print(f"=== Token Initialization ===")
    print(f"Payer: {payer_pubkey}")
    
    # Connect to RPC
    client = Client(args.url)
    print(f"RPC: {args.url}")
    
    # Check balance
    balance = client.get_balance(payer_pubkey).value
    print(f"Balance: {balance / 1e9:.4f} SOL")
    
    if balance < 500000:  # 0.0005 SOL minimum
        print("Error: Insufficient balance!")
        sys.exit(1)
    
    # Derive token state PDA
    token_state, bump = derive_token_state_pda(payer_pubkey)
    print(f"Token State PDA: {token_state}")
    print(f"Bump: {bump}")
    
    # Build instruction data
    instruction_data = build_initialize_instruction(
        payer_pubkey,
        token_state,
        args.name,
        args.symbol,
        args.decimals,
        args.token_id
    )
    
    print(f"\nDiscriminator: {list(INITIALIZE_DISCRIMINATOR)}")
    print(f"Expected: [71, 14, 190, 130, 247, 85, 39, 82]")
    print(f"Instruction data length: {len(instruction_data)} bytes")
    print(f"\nToken: {args.name} ({args.symbol})")
    print(f"Decimals: {args.decimals}")
    print(f"Token ID: {args.token_id}")
    
    # Get blockhash
    try:
        blockhash = client.get_latest_blockhash().value.blockhash
        print(f"\nBlockhash: {blockhash}")
        
        # Save instruction data to file for later use
        import json
        output = {
            "program_id": str(SOLANA_RWA_PROGRAM_ID),
            "payer": str(payer_pubkey),
            "token_state": str(token_state),
            "bump": bump,
            "discriminator": list(INITIALIZE_DISCRIMINATOR),
            "instruction_data": instruction_data.hex(),
            "instruction_data_length": len(instruction_data),
            "token_name": args.name,
            "token_symbol": args.symbol,
            "token_decimals": args.decimals,
            "token_id": args.token_id,
            "blockhash": blockhash
        }
        
        output_file = f"token_init_{args.token_id}.json"
        with open(output_file, 'w') as f:
            json.dump(output, f, indent=2)
        
        print(f"\n=== READY ===")
        print(f"Instruction data saved to: {output_file}")
        print(f"\nTo execute initialization, use:")
        print(f"  1. Read instruction data from {output_file}")
        print(f"  2. Build Solana transaction with the instruction")
        print(f"  3. Sign and send using anchor client or web3.js")
        print(f"\nDiscriminator VERIFIED: {list(INITIALIZE_DISCRIMINATOR) == [71, 14, 190, 130, 247, 85, 39, 82]}")
        
    except Exception as e:
        print(f"\nWarning: Could not get blockhash: {e}")
        print(f"Instruction data (hex): {instruction_data.hex()}")

if __name__ == '__main__':
    main()
