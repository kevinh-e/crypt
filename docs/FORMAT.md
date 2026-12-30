# Crypt vault file format

> [!IMPORTANT]
> Not finalized. Don't produce permanent vault files until migration rules are defined. `TBD` marks unfixed values.

## Preamble (all versions)

Same position, width and encoding in every version.

| Offset | Size (bytes) | Type | Field        | Notes                   |
| ------ | ------------ | ---- | ------------ | ----------------------- |
| 0      | TBD          | TBD  | magic number | identifies a Crypt vault |
| TBD    | TBD          | TBD  | version      | selects a section below |

## Version 1

### Algorithms

| Purpose   | Algorithm                 | Parameters                              |
| --------- | ------------------------- | --------------------------------------- |
| KDF       | Argon2id v0x13 (RFC 9106) | below                                   |
| Data AEAD | XChaCha20-Poly1305        | 256-bit key, 192-bit nonce, 128-bit tag |
| Wrap AEAD | TBD                       | TBD                                     |

KDF parameters for new slots (RFC 9106 §4, second option). Reads use the slot's stored parameters.

| Parameter | Value             |
| --------- | ----------------- |
| `t_cost`  | 3                 |
| `p_cost`  | 4                 |
| `m_cost`  | 2^16 KiB (64 MiB) |
| salt      | 128 bits          |
| output    | 256 bits          |

### Layout

Header, key slots, data, in order after the preamble.

#### Header

| Offset | Size (bytes) | Type | Field      | Notes                   |
| ------ | ------------ | ---- | ---------- | ----------------------- |
| 0      | TBD          | TBD  | slot count | number of key slots     |

#### Key slot

Repeated `slot count` times. Each wraps the same DEK under its own KEK.

| Offset | Size (bytes) | Type  | Field                    | Notes                 |
| ------ | ------------ | ----- | ------------------------ | --------------------- |
| 0      | TBD          | TBD   | key type                 |                       |
| TBD    | TBD          | TBD   | argon2 version + variant | Argon2id, 0x13        |
| TBD    | TBD          | TBD   | argon2 `m_cost`          | KiB                   |
| TBD    | TBD          | TBD   | argon2 `t_cost`          | passes                |
| TBD    | TBD          | TBD   | argon2 `p_cost`          | lanes                 |
| TBD    | TBD          | bytes | argon2 salt              | unique per slot       |
| TBD    | TBD          | bytes | DEK nonce                | wrap nonce            |
| TBD    | 32           | bytes | wrapped DEK              | encrypted 256-bit DEK |
| TBD    | 16           | bytes | DEK tag                  |                       |

#### Data

| Offset | Size (bytes)          | Type  | Field            | Notes                    |
| ------ | --------------------- | ----- | ---------------- | ------------------------ |
| 0      | 24                    | bytes | data nonce       | fresh per save           |
| 24     | plaintext length + 16 | bytes | ciphertext + tag | extent TBD               |

### Authenticated data

AAD for wrap and data operations: TBD.

### Limits

Maximum accepted slot count, Argon2 costs and lengths before allocation: TBD.
