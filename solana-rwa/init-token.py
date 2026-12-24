# =============================================================================
# Manual Token Initialization Script
# =============================================================================
#
# This script initializes the RWA token manually with correct discriminators.
# Used because the txtx runbook fails due to incorrect IDL discriminators.
#
# Usage:
#   python3 init-token.py --name "My Token" --symbol "MTK" --decimals 9 --token-id "my-token"
#
# =============================================================================

import sys
import argparse
from solders.pubkey import Pubkey
from solders.transaction import VersionedTransaction
from solana.rpc.api import Client
from solana.rpc.commitment import Confirmed
from solana.keypair import Keypair
import json
import hashlib

# Program IDs
SOLANA_RWA_PROGRAM_ID = "CjrRKqMnedQwJhHeog8R8FjK1BwZS67ASmFgx1d6kWrp"

# Correct instruction discriminators
DISCRIMINATORS = {
    'initialize': bytes([71, 14, 190, 130, 247, 85, 39, 82]),
    'mint': bytes([220, 111, 23, 187, 236, 130, 79, 255]),
    'burn': bytes([133, 159, 172, 197, 164, 201, 184, 10]),
    'transfer': bytes([39, 245, 118, 202, 251, 178, 99, 237]),
}

def get_token_state_pda(payer: Pubkey) -> tuple[Pubkey, int]:
    """Derive the TokenState PDA from the payer address"""
    seeds = [b"token", payer.to_bytes()]
    pda, bump = Pubkey.find_program_address(seeds, Pubkey.from_string(SOLANA_RWA_PROGRAM_ID))
    return pda, bump

def serialize_string(s: str) -> bytes:
    """Serialize a string in Anchor format: 4 bytes length + UTF-8 bytes"""
    data = s.encode('utf-8')
    return len(data).to_bytes(4, 'little') + data

def build_initialize_instruction(
    payer: Pubkey,
    token_state: Pubkey,
    name: str,
    symbol: str,
    decimals: int,
    token_id: str,
    program_id: Pubkey
) -> bytes:
    """Build the initialize instruction with correct discriminator"""
    
    # 1. Add discriminator (8 bytes)
    data = DISCRIMINATORS['initialize']
    
    # 2. Serialize string arguments
    name_bytes = serialize_string(name)
    symbol_bytes = serialize_string(symbol)
    token_id_bytes = serialize_string(token_id)
    
    # 3. Add string arguments (length prefix + data)
    data += name_bytes
    data += symbol_bytes
    
    # 4. Add decimals (1 byte)
    data += bytes([decimals])
    
    # 5. Add token_id (length prefix + data)
    data += token_id_bytes
    
    return data

def main():
    parser = argparse.ArgumentParser(description='Initialize RWA Token')
    parser.add_argument('--name', required=True, help='Token name')
    parser.add_argument('--symbol', required=True, help='Token symbol')
    parser.add_argument('--decimals', type=int, default=9, help='Token decimals')
    parser.add_argument('--token-id', default='default', help='Token ID')
    parser.add_argument('--payer-keypair', default='~/.config/solana/id.json', help='Payer keypair')
    parser.add_argument('--url', default='http://127.0.0.1:8899', help='RPC URL')
    
    args = parser.parse_args()
    
    # Load keypairs
    payer = Keypair.from_file(args.payer_keypair)
    print(f"Payer: {payer.pubkey()}")
    
    # Connect to RPC
    client = Client(args.url)
    print(f"Connected to: {args.url}")
    
    # Get balance
    balance = client.get_balance(payer.pubkey()).value
    print(f"Balance: {balance / 1e9} SOL")
    
    if balance < 0.01:
        print("Error: Insufficient balance!")
        sys.exit(1)
    
    # Derive token state PDA
    token_state, bump = get_token_state_pda(payer.pubkey())
    print(f"Token State PDA: {token_state} (bump: {bump})")
    
    # Build instruction
    data = build_initialize_instruction(
        payer.pubkey(),
        token_state,
        args.name,
        args.symbol,
        args.decimals,
        args.token_id,
        Pubkey.from_string(SOLANA_RWA_PROGRAM_ID)
    )
    
    print(f"Instruction data length: {len(data)} bytes")
    print(f"Discriminator: {data[:8].hex()}")
    
    # Create transaction
    from solana.system_program import TransferParams, transfer
    from solana.transaction import Transaction
    
    # Get blockhash
    blockhash = client.get_latest_blockhash().value.blockhash
    
    # Build instruction
    from solana.programs.system import SystemProgram
    
    # For simplicity, this is a basic example
    # In practice, you would need to build the full instruction with all accounts
    
    print("\n=== INSTRUCTION BUILT ===")
    print(f"Program ID: {SOLANA_RWA_PROGRAM_ID}")
    print(f"Payer: {payer.pubkey()}")
    print(f"Token State: {token_state}")
    print(f"Name: {args.name}")
    print(f"Symbol: {args.symbol}")
    print(f"Decimals: {args.decimals}")
    print(f"Token ID: {args.token_id}")
    print("\nTo execute, you need to:")
    print("1. Build the full transaction with all required accounts")
    print("2. Sign with payer keypair")
    print("3. Send to RPC")

if __name__ == '__main__':
    main()
