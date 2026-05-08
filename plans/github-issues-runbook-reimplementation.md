# GitHub Issues for Runbook Re-implementation

> **Date:** 2026-05-08
> **Project:** Solana RWA Tokenization Platform
> **Source:** Comprehensive Project Analysis ([`plans/comprehensive-project-analysis.md`](plans/comprehensive-project-analysis.md))

---

## Issue List Overview

| # | Issue Title | Priority | Component |
|---|-------------|----------|-----------|
| 1 | Re-implement deployment runbook with `svm::deploy_program` for localnet/devnet | P0 | IaC/Runbooks |
| 2 | Add post-deployment verification runbook | P1 | IaC/Runbooks |
| 3 | Implement upgrade runbook for program version updates | P1 | IaC/Runbooks |
| 4 | Add token-operations runbook for mint/transfer/freezing | P2 | IaC/Runbooks |
| 5 | Integrate full Anchor SDK into frontend | P0 | Frontend |
| 6 | Add React Query provider for data fetching/caching | P1 | Frontend |
| 7 | Fix program ID consistency across configuration files | P1 | Configuration |
| 8 | Add comprehensive wallet error handling | P2 | Frontend |

---

## Issue #1: Re-implement deployment runbook with `svm::deploy_program` for localnet/devnet

### Title
```
Re-implement deployment runbook with `svm::deploy_program` for localnet/devnet
```

### Description

#### Current Problem
The current deployment runbook at [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx:1) no longer performs actual program deployment. It only defines variables and outputs program IDs, requiring developers to manually run `anchor deploy` before running the initialization runbooks.

From [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx:34-42):
> The txtx `svm::deploy_program` command generates a random keypair for each deployment, which doesn't match the fixed program IDs defined in `declare_id!()` macros. This causes a "program keypair does not match program pubkey found in IDL" error.

This is a valid concern for **mainnet** deployment where program IDs must be deterministic, but it should NOT prevent using `svm::deploy_program` for **localnet** and **devnet** environments.

#### Required Changes

1. **Create environment-specific deployment logic:**
   - For `localnet`: Use `svm::deploy_program` with Surfnet's direct account write mechanism
   - For `devnet`: Use `svm::deploy_program` with pre-generated keypairs stored in signer files
   - For `mainnet`: Keep the current approach (manual `anchor deploy`)

2. **Update [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx):**
   - Restore `svm::deploy_program` actions for all three programs
   - Add conditional logic for environment-specific deployment strategies
   - Ensure proper dependency order: compliance_aggregator → identity_registry → solana_rwa

3. **Update signer files:**
   - [`solana-rwa/runbooks/deployment/signers.localnet.tx`](solana-rwa/runbooks/deployment/signers.localnet.tx) - Use Surfnet default keypair
   - [`solana-rwa/runbooks/deployment/signers.devnet.tx`](solana-rwa/runbooks/deployment/signers.devnet.tx) - Use pre-generated program keypairs
   - [`solana-rwa/runbooks/deployment/signers.mainnet.tx`](solana-rwa/runbooks/deployment/signers.mainnet.tx) - Keep current approach

4. **Update [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml):**
   - Add deployment state management
   - Configure environment-specific variables

#### Acceptance Criteria
- [ ] `txtx run deployment --env localnet` deploys all three programs and initializes them
- [ ] `txtx run deployment --env devnet` deploys all three programs and initializes them
- [ ] Program IDs from `declare_id!()` match deployed program IDs
- [ ] State is cached in `.surfpool/state/` to avoid redundant deployments
- [ ] Documentation updated to reflect new workflow

#### Files to Modify
- [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx)
- [`solana-rwa/runbooks/deployment/signers.*.tx`](solana-rwa/runbooks/deployment/)
- [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml)
- [`solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md`](solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md)

---

## Issue #2: Add post-deployment verification runbook

### Title
```
Add post-deployment verification runbook to validate program deployment
```

### Description

#### Current Problem
After deployment, there is no automated verification that programs were deployed correctly. The current system relies on manual comparison of program IDs.

#### Required Changes

1. **Create new runbook at [`solana-rwa/runbooks/post-deployment-verify/main.tx`](solana-rwa/runbooks/post-deployment-verify/main.tx):**
   - Verify all three program IDs match expected values
   - Check that initialization accounts exist on-chain
   - Verify program can be called (test `initialize` idempotency)

2. **Add verification commands to [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml):**
   ```yaml
   - name: post-deployment-verify
     description: Verify program deployment and initialization
     location: ./runbooks/post-deployment-verify
   ```

3. **Create verification script at [`solana-rwa/scripts/verify-deployment.sh`](solana-rwa/scripts/verify-deployment.sh):**
   - Compare deployed program IDs with expected values
   - Check IDL consistency
   - Validate PDA derivations

#### Acceptance Criteria
- [ ] `txtx run post-deployment-verify --env localnet` validates deployment
- [ ] Script detects program ID mismatches
- [ ] Script verifies IDL consistency
- [ ] Output shows pass/fail for each verification step

#### Files to Create/Modify
- [`solana-rwa/runbooks/post-deployment-verify/main.tx`](solana-rwa/runbooks/post-deployment-verify/main.tx) (new)
- [`solana-rwa/scripts/verify-deployment.sh`](solana-rwa/scripts/verify-deployment.sh) (new)
- [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml)
- [`solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md`](solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md)

---

## Issue #3: Implement upgrade runbook for program version updates

### Title
```
Implement upgrade runbook for program version updates with state preservation
```

### Description

#### Current Problem
The [`txtx.yml`](solana-rwa/txtx.yml:87) defines an `upgrade` runbook that references `./runbooks/upgrade`, but this runbook directory does not exist. Program upgrades on Solana require special handling to preserve state while updating the program code.

#### Required Changes

1. **Create new runbook at [`solana-rwa/runbooks/upgrade/main.tx`](solana-rwa/runbooks/upgrade/main.tx):**
   - Build new program version using `anchor build`
   - Upgrade each program while preserving state
   - Verify upgrade success

2. **Implement upgrade process:**
   ```tx
   action "upgrade_solana_rwa" "svm::deploy_program" {
       description = "Upgrade solana_rwa program (preserves state)"
       program = svm::get_program_from_anchor_project("solana_rwa")
       authority = signer.authority
       upgrade = true  # Flag to indicate upgrade vs new deployment
   }
   ```

3. **Add upgrade order enforcement:**
   - Upgrade in reverse dependency order: solana_rwa → identity_registry → compliance_aggregator

4. **Add post-upgrade verification:**
   - Verify state accounts still exist
   - Verify program can still be called

#### Acceptance Criteria
- [ ] `txtx run upgrade --env devnet` upgrades all programs
- [ ] State is preserved during upgrade
- [ ] Upgrade order is enforced (reverse dependency order)
- [ ] Post-upgrade verification passes

#### Files to Create/Modify
- [`solana-rwa/runbooks/upgrade/main.tx`](solana-rwa/runbooks/upgrade/main.tx) (new)
- [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml)
- [`solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md`](solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md)

---

## Issue #4: Add token-operations runbook for mint/transfer/freezing

### Title
```
Add token-operations runbook for mint, transfer, freeze/unfreeze operations
```

### Description

#### Current Problem
The [`txtx.yml`](solana-rwa/txtx.yml:66) defines a `token-operations` runbook that references `./runbooks/token-operations`, but this directory does not exist. The project needs runbooks for common token operations.

#### Required Changes

1. **Create new runbook at [`solana-rwa/runbooks/token-operations/main.tx`](solana-rwa/runbooks/token-operations/main.tx):**
   - Mint tokens to an account
   - Transfer tokens between accounts
   - Freeze/unfreeze accounts
   - Add/remove agents
   - Transfer authority

2. **Define operations as separate actions:**
   ```tx
   action "mint_tokens" "svm::process_instructions" {
       description = "Mint tokens to recipient"
       instruction {
           program_id = variable.solana_rwa_program_id
           instruction_name = "mint"
           # ... arguments
       }
   }
   ```

3. **Create environment-specific signer files:**
   - [`solana-rwa/runbooks/token-operations/signers.localnet.tx`](solana-rwa/runbooks/token-operations/signers.localnet.tx)
   - [`solana-rwa/runbooks/token-operations/signers.devnet.tx`](solana-rwa/runbooks/token-operations/signers.devnet.tx)

#### Acceptance Criteria
- [ ] `txtx run token-operations --env localnet --action mint` mints tokens
- [ ] `txtx run token-operations --env localnet --action transfer` transfers tokens
- [ ] `txtx run token-operations --env localnet --action freeze` freezes account
- [ ] All operations properly sign transactions

#### Files to Create/Modify
- [`solana-rwa/runbooks/token-operations/main.tx`](solana-rwa/runbooks/token-operations/main.tx) (new)
- [`solana-rwa/runbooks/token-operations/signers.*.tx`](solana-rwa/runbooks/token-operations/) (new)
- [`solana-rwa/txtx.yml`](solana-rwa/txtx.yml)
- [`solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md`](solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md)

---

## Issue #5: Integrate full Anchor SDK into frontend

### Title
```
Integrate full Anchor SDK into frontend to replace manual instruction building
```

### Description

#### Current Problem
The frontend uses a custom Anchor client ([`web/src/anchor/client.ts`](web/src/anchor/client.ts:1)) that manually builds instructions based on the program IDLs. This approach:
- May drift from the IDL over time
- Lacks type safety
- Requires manual Borsh serialization/deserialization
- Does not benefit from Anchor's error handling

From [`web/SOLANA_INTEGRATION_DOCUMENTATION.md`](web/SOLANA_INTEGRATION_DOCUMENTATION.md:640-673):
> The frontend uses manual instruction building which may drift from IDL.

#### Required Changes

1. **Create Anchor provider setup in [`web/src/providers/SolanaProvider.tsx`](web/src/providers/SolanaProvider.tsx):**
   ```typescript
   import { Program, AnchorProvider } from '@coral-xyz/anchor';
   import solanaRwaIdl from '@/anchor/idl/solana-rwa.json';
   
   export function useAnchorProgram() {
     const { connection } = useConnection();
     const wallet = useWallet();
     
     return useMemo(() => {
       const provider = new AnchorProvider(connection, wallet, {
         preflightCommitment: 'confirmed',
       });
       return new Program(solanaRwaIdl as Idl, provider);
     }, [connection, wallet]);
   }
   ```

2. **Update hooks to use Anchor program:**
   - [`web/src/hooks/useTokenActions.ts`](web/src/hooks/useTokenActions.ts)
   - [`web/src/hooks/useComplianceActions.ts`](web/src/hooks/useComplianceActions.ts)
   - [`web/src/hooks/useIdentityActions.ts`](web/src/hooks/useIdentityActions.ts)

3. **Replace manual instruction building with Anchor method calls:**
   ```typescript
   // Before (manual)
   const ix = buildMintInstruction(token, agent, recipient, amount);
   
   // After (Anchor)
   const sig = await program.methods.mint(amount).accounts({...}).rpc();
   ```

#### Acceptance Criteria
- [ ] All hooks use Anchor program methods instead of manual instructions
- [ ] Type safety for all instruction arguments
- [ ] Proper error handling from Anchor SDK
- [ ] No regression in functionality
- [ ] Tests pass

#### Files to Modify
- [`web/src/providers/SolanaProvider.tsx`](web/src/providers/SolanaProvider.tsx)
- [`web/src/hooks/useTokenActions.ts`](web/src/hooks/useTokenActions.ts)
- [`web/src/hooks/useComplianceActions.ts`](web/src/hooks/useComplianceActions.ts)
- [`web/src/hooks/useIdentityActions.ts`](web/src/hooks/useIdentityActions.ts)
- [`web/src/anchor/client.ts`](web/src/anchor/client.ts)
- [`web/SOLANA_INTEGRATION_DOCUMENTATION.md`](web/SOLANA_INTEGRATION_DOCUMENTATION.md)

---

## Issue #6: Add React Query provider for data fetching/caching

### Title
```
Add React Query provider for centralized data fetching and caching
```

### Description

#### Current Problem
The frontend lacks a React Query provider for data fetching and caching. Each hook implements its own data fetching logic, leading to:
- Duplicate API calls
- Inconsistent caching strategies
- No automatic refetching on window focus
- No optimistic updates

From [`web/SOLANA_INTEGRATION_DOCUMENTATION.md`](web/SOLANA_INTEGRATION_DOCUMENTATION.md:626-635):
> Missing React Query provider - No centralized data fetching/caching.

#### Required Changes

1. **Create React Query provider in [`web/src/app/layout.tsx`](web/src/app/layout.tsx):**
   ```typescript
   import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
   
   const queryClient = new QueryClient({
     defaultOptions: {
       queries: {
         refetchOnWindowFocus: false,
         retry: 2,
         staleTime: 5000,
       },
     },
   });
   
   export default function RootLayout({ children }) {
     return (
       <html lang="en">
         <body>
           <QueryClientProvider client={queryClient}>
             <SolanaProvider network="localnet">
               {children}
             </SolanaProvider>
           </QueryClientProvider>
         </body>
       </html>
     );
   }
   ```

2. **Update hooks to use React Query:**
   - [`web/src/hooks/useTokenList.ts`](web/src/hooks/useTokenList.ts) → `useQuery` for token list
   - [`web/src/hooks/useTokenQuery.ts`](web/src/hooks/useTokenQuery.ts) → `useQuery` for token state
   - [`web/src/hooks/useComplianceActions.ts`](web/src/hooks/useComplianceActions.ts) → `useMutation` for compliance operations

3. **Add invalidation triggers after mutations:**
   ```typescript
   const { mutate: mint } = useMutation({
     mutationFn: (args) => program.methods.mint(args.amount).rpc(),
     onSuccess: () => {
       queryClient.invalidateQueries({ queryKey: ['tokenList'] });
     },
   });
   ```

#### Acceptance Criteria
- [ ] React Query provider is configured in root layout
- [ ] All data fetching uses `useQuery` or `useSuspenseQuery`
- [ ] Mutations properly invalidate related queries
- [ ] No duplicate API calls
- [ ] Loading/error states handled consistently

#### Files to Modify
- [`web/src/app/layout.tsx`](web/src/app/layout.tsx)
- [`web/src/hooks/useTokenList.ts`](web/src/hooks/useTokenList.ts)
- [`web/src/hooks/useTokenQuery.ts`](web/src/hooks/useTokenQuery.ts)
- [`web/src/hooks/useSolanaConnection.ts`](web/src/hooks/useSolanaConnection.ts)
- [`web/package.json`](web/package.json) (add `@tanstack/react-query` if not present)

---

## Issue #7: Fix program ID consistency across configuration files

### Title
```
Fix program ID consistency across configuration files
```

### Description

#### Current Problem
There are program ID inconsistencies across different configuration files:

| File | compliance_aggregator | identity_registry | solana_rwa |
|------|----------------------|-------------------|------------|
| [`solana-rwa/Anchor.toml`](solana-rwa/Anchor.toml:13) | `7cURjJvyf3oe6JsuVxS9EiVHKNauiFj7Gao3THzZSnpb` | `5SeHm9i7CcgHqF9UBYBtGbzqf3F3FWFETQF8AxfU2Rce` | `2XuB3ngjvJkMTxB82eM9NszBUGNovjuJUs4mzdez7EEX` |
| [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx:46-48) | `9EbDbR12nkLx2t7iYDJCgvJrELM1cDKqLQHgVWG3vzY7` | `6ULwDvPcDHFVET7oi172RSvE51oGmLC8PajxfnzVH5fc` | `6XDDBdZm8pqamteHWRHS2A8Ka4Pb6BkN5nCpWxWCzVpe` |
| [`web/src/config/solana.ts`](web/src/config/solana.ts:18) | (fallback) | (fallback) | (fallback) |

The runbook program IDs differ from the Anchor.toml program IDs. This is because the runbook IDs were from a previous deployment, while Anchor.toml has the current `declare_id!()` values.

#### Required Changes

1. **Update [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx):**
   - Update program IDs to match `declare_id!()` macros in source code
   - Add comments explaining where IDs come from

2. **Update [`web/src/config/solana.ts`](web/src/config/solana.ts):**
   - Remove hardcoded fallback IDs
   - Fetch program IDs from on-chain or configuration account

3. **Create centralized program ID configuration:**
   - Add [`solana-rwa/PROGRAM_IDS.md`](solana-rwa/PROGRAM_IDS.md) with current IDs
   - Update IDs after each deployment

#### Acceptance Criteria
- [ ] All program IDs match `declare_id!()` macros in source code
- [ ] No hardcoded fallback IDs in frontend
- [ ] Documentation updated with current program IDs
- [ ] Verification script checks ID consistency

#### Files to Modify
- [`solana-rwa/runbooks/deployment/main.tx`](solana-rwa/runbooks/deployment/main.tx)
- [`web/src/config/solana.ts`](web/src/config/solana.ts)
- [`solana-rwa/Anchor.toml`](solana-rwa/Anchor.toml)
- [`solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md`](solana-rwa/docs/SURFPOL_DEPLOYMENT_SYSTEM.md)

---

## Issue #8: Add comprehensive wallet error handling

### Title
```
Add comprehensive wallet error handling for all transaction operations
```

### Description

#### Current Problem
The frontend has incomplete error handling for wallet rejections and transaction failures. From [`web/SOLANA_INTEGRATION_DOCUMENTATION.md`](web/SOLANA_INTEGRATION_DOCUMENTATION.md:598-605):
> Missing wallet error handling - Incomplete error handling for wallet rejections.

#### Required Changes

1. **Create error handling utility in [`web/src/utils/wallet-errors.ts`](web/src/utils/wallet-errors.ts):**
   ```typescript
   export function formatWalletError(error: Error): string {
     if (error.message.includes('User rejected')) {
       return 'Transaction rejected by user';
     }
     if (error.message.includes('insufficient funds')) {
       return 'Insufficient SOL for fees';
     }
     // ... more error types
   }
   ```

2. **Update notification system in [`web/src/components/NotificationContainer.tsx`](web/src/components/NotificationContainer.tsx):**
   - Add error type icons
   - Add retry buttons for recoverable errors
   - Show transaction links for successful transactions

3. **Update all hooks to use standardized error handling:**
   - [`web/src/hooks/useSolanaTransaction.ts`](web/src/hooks/useSolanaTransaction.ts)
   - [`web/src/hooks/useTransferOperations.ts`](web/src/hooks/useTransferOperations.ts)
   - [`web/src/hooks/useFreezeOperations.ts`](web/src/hooks/useFreezeOperations.ts)

#### Acceptance Criteria
- [ ] All wallet errors are formatted user-friendly messages
- [ ] Error notifications include retry buttons for recoverable errors
- [ ] Transaction links shown for successful transactions
- [ ] No raw error messages shown to users

#### Files to Create/Modify
- [`web/src/utils/wallet-errors.ts`](web/src/utils/wallet-errors.ts) (new)
- [`web/src/components/NotificationContainer.tsx`](web/src/components/NotificationContainer.tsx)
- [`web/src/hooks/useSolanaTransaction.ts`](web/src/hooks/useSolanaTransaction.ts)
- [`web/SOLANA_INTEGRATION_DOCUMENTATION.md`](web/SOLANA_INTEGRATION_DOCUMENTATION.md)

---

## Implementation Priority and Dependencies

```mermaid
graph TD
    A[Issue 7: Fix Program IDs] --> B[Issue 1: Re-implement Deployment Runbook]
    B --> C[Issue 2: Post-Deployment Verification]
    B --> D[Issue 3: Upgrade Runbook]
    B --> E[Issue 4: Token Operations Runbook]
    A --> F[Issue 5: Integrate Anchor SDK]
    F --> G[Issue 6: React Query Provider]
    F --> H[Issue 8: Wallet Error Handling]
    
    style A fill:#f9f,stroke:#333
    style B fill:#f96,stroke:#333
    style C fill:#ff9,stroke:#333
    style D fill:#ff9,stroke:#333
    style E fill:#ff9,stroke:#333
    style F fill:#f96,stroke:#333
    style G fill:#ff9,stroke:#333
    style H fill:#ff9,stroke:#333
```

### Priority Summary
- **P0 (Critical):** Issue 1, Issue 5 - Block all other work
- **P1 (Important):** Issue 2, Issue 3, Issue 4, Issue 6, Issue 7 - Enable production readiness
- **P2 (Nice to have):** Issue 8 - Improve user experience
