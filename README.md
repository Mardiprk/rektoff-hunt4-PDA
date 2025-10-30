## Hunt 4: PDA Collisions & Denial of Service (Fixed Version)

### Overview

This Solana Anchor program (`hunting`) manages user profiles and NFT listings.
It was analyzed and patched to address **Denial of Service (DoS)**, **arithmetic overflow**, and **unauthorized authority changes** vulnerabilities.
All fixes were tested successfully on **Devnet**.

Main Repo: https://github.com/mario-eth/rektoff-solana-bootcamp-lectures/tree/main/lecture_2/account_2

---

### Fix Summary

#### **Fix 1 — Line 14**

```rust
require!(username.len() <= 32, MarketplaceError::UsernameTooLong);
```

**Issue:**
The `username` input had no limit, allowing attackers to supply large data and cause **DoS** during serialization or memory allocation.

**Fix:**
Added a validation check to restrict usernames to 32 characters.

**Impact:**
Prevents DoS attacks and excessive memory usage from large input sizes.

---

#### **Fix 2 — Line 54**

```rust
profile.nft_count = profile.nft_count.checked_add(1).ok_or(MarketplaceError::Overflow)?;
```

**Issue:**
Used `+=` without overflow protection.
This could wrap `nft_count` around to zero on reaching `u64::MAX`.

**Fix:**
Replaced with `.checked_add()` and an explicit error handler.

**Impact:**
Ensures arithmetic safety, prevents overflow-based logic corruption.

---

#### **Fix 3 — Line 97**

```rust
pub authority: Signer<'info>,
```

**Issue:**
Previously defined as `UncheckedAccount`, meaning **anyone** could call `update_profile_authority` without being the true owner.

**Fix:**
Made `authority` a required signer to enforce ownership verification.

**Impact:**
Prevents unauthorized authority changes and privilege escalation.

---

### **Fix 4 — Line 80**

* Added `username.as_ref()` in PDA seed derivation for uniqueness:

  ```rust
  seeds = [b"profile", authority.key().as_ref(), username.as_ref()],
  ```

  This prevents **PDA pre-creation/front-running attacks**.

---

### ✅ Test Results (Devnet)

All program functions were tested successfully on **Solana Devnet** using Anchor tests.
Each test returned a valid **transaction signature** and completed without errors.

| Action                 | Transaction                                                                                                                                                                                                               | Status   | Time   |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- | ------ |
| **Init Profile**       | [472ieZQK35NWEjZBguCyBLMYmtWGLZiAEWweQC6ARmMTbqweqQN5TsytbEeVEe3NYmdcrje2fY8evnhsqGdHGN31](https://solscan.io/tx/472ieZQK35NWEjZBguCyBLMYmtWGLZiAEWweQC6ARmMTbqweqQN5TsytbEeVEe3NYmdcrje2fY8evnhsqGdHGN31?cluster=devnet) | ✔ Passed | 390 ms |
| **List NFT**           | [4cp189Pd1BA9cCRm3q93dXn4pEjFMV3GzewgZNeYURKkJ7tWPTvt1Yd3eMA9UNBGAiQbBJX9n853QD46S57HSZs7](https://solscan.io/tx/4cp189Pd1BA9cCRm3q93dXn4pEjFMV3GzewgZNeYURKkJ7tWPTvt1Yd3eMA9UNBGAiQbBJX9n853QD46S57HSZs7?cluster=devnet) | ✔ Passed | 404 ms |
| **Transfer Authority** | [wHxxmUnHHMsnjMh7Yhxw3rvmSCVgs6rrb9K7Q57Fe39gcBfH2JVfLdtYje27agGM4ZQEm9AekWBTKELm76eDpGq](https://solscan.io/tx/wHxxmUnHHMsnjMh7Yhxw3rvmSCVgs6rrb9K7Q57Fe39gcBfH2JVfLdtYje27agGM4ZQEm9AekWBTKELm76eDpGq?cluster=devnet)   | ✔ Passed | 406 ms |

✅ **All 3 tests passed successfully (1 s total)**

```
3 passing (1s)
Done in 2.73s
```

---

### 📤 Submission Info

**Assignment:** Hunt 4 – PDA Collisions & Denial of Service
**Bootcamp:** Rektoff.xyz
**Status:** ✅ Fixed & Tested
**Author:** Prakash Mardi
**Cluster:** Devnet
**Program ID:** 9jDxrytrryLv31RNjccS8qAatqpYuzKVvXKTihCTBCEC

---
