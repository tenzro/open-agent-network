// SPDX-License-Identifier: Apache-2.0
pragma solidity ^0.8.24;

/// @title  OAN Handle Registry
/// @notice Canonical Solidity interface for on-chain Handle Registry contracts.
///         Defined by TNIP-007 §4.4. An on-chain Handle Registry binds a
///         keccak256-hashed handle name to a DID. Implementations may extend
///         (e.g., ENS bridges, ERC-8004 Identity Registry adapters) but the
///         core read interface is fixed.
/// @dev    `did` is stored as `bytes` rather than a fixed-length type to
///         accommodate variable-length DID strings (did:web, did:tf, etc.).
///         `handleHash` is `keccak256(NFC(name))` where `name` is the LHS of
///         the handle (without `@root`); the chain id and contract address
///         together determine the root.
interface IOANHandleRegistry {
    /* ----------------------------- Events --------------------------------- */

    /// @notice Emitted when a handle is bound to a DID.
    event HandleBound(
        bytes32 indexed handleHash,
        bytes did,
        address indexed controller,
        bytes32 agentCardCid,
        uint64 issuedAt
    );

    /// @notice Emitted when a handle is transferred to a new DID.
    event HandleTransferred(
        bytes32 indexed handleHash,
        bytes oldDid,
        bytes newDid,
        address indexed oldController,
        address indexed newController,
        uint64 effectiveAt
    );

    /// @notice Emitted when a handle is revoked (removed without re-binding).
    event HandleRevoked(bytes32 indexed handleHash, bytes did, uint64 revokedAt);

    /* ----------------------------- Errors --------------------------------- */

    error HandleAlreadyBound(bytes32 handleHash);
    error HandleNotFound(bytes32 handleHash);
    error NotController(address caller, address expected);
    error InvalidDid();

    /* ----------------------------- Reads ---------------------------------- */

    /// @notice Resolve a handle hash to its bound record.
    /// @return did            Bound DID as a UTF-8 byte string.
    /// @return controller     EVM address authorized to transfer/revoke.
    /// @return agentCardCid   Optional Mesh CID hint for the AgentCard.
    /// @return issuedAt       Unix seconds when first bound.
    function resolveHandle(bytes32 handleHash)
        external
        view
        returns (
            bytes memory did,
            address controller,
            bytes32 agentCardCid,
            uint64 issuedAt
        );

    /// @notice True if `handleHash` is currently bound (not revoked).
    function isBound(bytes32 handleHash) external view returns (bool);

    /* ----------------------------- Writes --------------------------------- */

    /// @notice Bind a handle to a DID. Caller becomes the controller.
    /// @dev    MUST revert with `HandleAlreadyBound` if `handleHash` is bound.
    function bindHandle(
        bytes32 handleHash,
        bytes calldata did,
        bytes32 agentCardCid
    ) external;

    /// @notice Transfer a handle to a new DID and (optionally) a new controller.
    /// @dev    MUST revert with `NotController` if msg.sender is not the
    ///         current controller.
    function transferHandle(
        bytes32 handleHash,
        bytes calldata newDid,
        address newController,
        bytes32 newAgentCardCid
    ) external;

    /// @notice Revoke a handle binding. The handle becomes available for
    ///         re-binding subject to registry policy (cooldown, auction, etc.).
    function revokeHandle(bytes32 handleHash) external;
}
