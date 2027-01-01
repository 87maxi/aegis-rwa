#!/bin/bash
# Script para verificar programas desplegados

PROGRAMS=(
    "compliance_aggregator:HU6knK2nmFvambfrvBaKupF4WmgEzkKKnHHS2nq5TjzA"
    "pyth_mock:A9TU16epm3RTrAXqpJo5AoPQVaoYcK2Ta458ke3HZAMs"
    "reserve_oracle:8PkPxzpb7dsPbNXH3ENkAeSoRF5RAjB4NvPCE6H2sV1J"
    "compliance_oracle:CrXqApjGyEWLPycNigLrEHvgpB9wAQvoAsqzK67sX9nt"
    "credential_issuer:F6CUhcV8WoRSRYaksPpCwYdNcPyi15TNc1dPUjimoXFz"
    "token_manager:A59auMkVQuWnzLW6a7KK2UrqiJPHGS9BPT9RDDCRLqaH"
    "identity_verifier:GjzxDTXCmbbLENhENyrfMM1V5UHEkuPePGk1fdNkT4qB"
    "compliance_hook_refactor:FSzHfpkP7gzYAfuMSKxk5Ki33sV1xpisMqsGbFA3YQDF"
    "aegis_ibc_receiver:9f6qw819bBZQ31Rt9zjwmRDYXny2KG4DuxGmXqFAjTtU"
    "proof_of_reserves:A8H1zNBjqYFNxbWeT6rHLYLdTb7xAhsZepZnLd3SZCwv"
)

echo "=== VERIFICACIÓN DE PROGRAMAS DESPLEGADOS EN SURFPOL ==="
echo ""

for prog in "${PROGRAMS[@]}"; do
    name="${prog%%:*}"
    id="${prog#*:}"
    
    result=$(curl -s -X POST http://localhost:8899 \
        -H "Content-Type: application/json" \
        -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"getAccountInfo\",\"params\":[\"${id}\",{\"encoding\":\"base64\"}]}")
    
    deployed=$(echo "$result" | python3 -c "
import sys, json
try:
    d = json.load(sys.stdin)
    if d.get('result') and d['result'].get('owner') == 'BPFLoaderUpgradeab1e111111111111111111111111':
        print('✅ DEPLOYED')
    else:
        print('❌ NOT DEPLOYED')
except:
    print('❌ ERROR')
" 2>/dev/null)
    
    printf "%-30s %s\n" "$name:" "$deployed"
done

echo ""
echo "=== VERIFICACIÓN COMPLETADA ==="
