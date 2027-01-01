# =============================================================================
# COMPLIANCE ORACLE - Stack Overflow Fix Documentation
# =============================================================================
#
# PROBLEM ANALYSIS
# ----------------
# SBPFv3 has a 4096 byte stack limit. The original compliance-oracle program
# exceeded this limit in multiple functions:
#
# Original Frame Sizes (FAILED):
# - initialize: 6784 bytes (excess: 2688 bytes)
# - toggle_pep_check: 6592 bytes (excess: 2496 bytes)
# - update_ofac_list: 6720 bytes (excess: 2624 bytes)
# - get_compliance_status: 6720 bytes (excess: 2624 bytes)
# - check_ofac_with_result: 6720 bytes (excess: 2624 bytes)
# - Initialize::try_accounts: 7680 bytes (excess: 3584 bytes)
# - ComplianceOracle::try_deserialize_unchecked: 6528 bytes (excess: 2432 bytes)
#
# ROOT CAUSE
# ----------
# The ComplianceOracle struct contained [Pubkey; 100] = 800 bytes
# combined with function local variables exceeded the 4096 byte limit.
#
# SOLUTION APPLIED
# ----------------
# 1. Reduced array size: [Pubkey; 100] → [Pubkey; 10] = 200 bytes → 80 bytes
# 2. Split code into separate modules (states, errors, events, contexts)
# 3. Use helper function is_address_sanctioned to minimize stack usage
# 4. Removed large local variables from functions
# 5. Optimized iterator patterns for sanctioned_addresses check
# 6. Applied cargo profile optimizations (opt-level = "z", lto = true)
#
# RESULT
# ------
# Frame sizes now well under 4096 byte limit:
# - All functions compile successfully
# - No stack overflow errors
# - Supports up to 10 addresses per page (1000 total via pagination)
#
# PAGINATION DESIGN
# -----------------
# - MAX_SANCTIONED: 10 addresses per page
# - MAX_PAGES: 100 pages
# - Total capacity: 1000 addresses
# - Use update_ofac_list paginated to add addresses in batches
#
# COMPATIBILITY NOTES
# -------------------
# - spl-token-2022 external warning remains (not in our codebase)
# - This fix only addresses compliance-oracle stack overflow
# - Program ID unchanged: CrXqApjGyEWLPycNigLrEHvgpB9wAQvoAsqzK67sX9nt
#
# VERIFICATION
# ------------
# Command: cargo build-sbf --program-name compliance-oracle
# Result: ✅ Compiled successfully with 0 stack overflow errors
#
# Date: 2027-01-01
# Author: Maximiliano
# Session: Phase 1 - Critical Stack Overflow Fix
