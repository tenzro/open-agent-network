// SPDX-License-Identifier: Apache-2.0
pragma solidity ^0.8.24;

/// @title  OAN ValidationRegistry
/// @notice Canonical Solidity interface for on-chain Validation Registry contracts
///         compatible with ERC-8004 Validation Registry. Defined by TNIP-005 §5.
/// @dev    The on-chain envelope carries record identifiers and a settlement-layer
///         binding. The full ValidationRecord lives off-chain (OAN Mesh, federated
///         registries, or vendor stores) addressable by `recordHash`.
///         Chain-agnostic identifiers (CAIP-2/-10/-19) are RECOMMENDED for any
///         field referencing another chain.
interface IOANValidationRegistry {
    /// @notice Verification mode discriminator.
    enum Mode {
        TeeAttested,
        ZkProven,
        Optimistic,
        Restaked
    }

    /// @notice Work-kind discriminator (mirrors ValidationRecord.work_kind).
    enum WorkKind {
        Inference,
        Settlement,
        SkillExecution,
        MeshStorage,
        CrossChainMessage,
        TrainingRound,
        Custom
    }

    /// @notice Record posted on-chain.
    /// @dev    `recordHash` is SHA-256 over the JCS-canonicalized off-chain
    ///         ValidationRecord (sans validator_signature). `settlementRef`
    ///         is opaque on-chain; the off-chain record is authoritative.
    struct Record {
        bytes32 recordHash;       // SHA-256 of off-chain ValidationRecord
        bytes32 workHash;         // hash of work product
        bytes32 agentDid;         // keccak256 of agent DID string
        bytes32 requesterDid;     // keccak256 of requester DID string
        bytes32 validatorDid;     // keccak256 of validator DID string
        Mode    mode;
        WorkKind workKind;
        uint64  issuedAt;         // unix seconds
        bytes   settlementRef;    // opaque (e.g. abi.encodePacked(chainId, txHash))
    }

    /* ----------------------------- Events --------------------------------- */

    /// @notice Emitted when a record is registered.
    event RecordRegistered(
        bytes32 indexed recordHash,
        bytes32 indexed agentDid,
        bytes32 indexed validatorDid,
        Mode mode,
        WorkKind workKind,
        uint64 issuedAt
    );

    /// @notice Emitted when an optimistic record is challenged.
    event RecordChallenged(
        bytes32 indexed recordHash,
        address indexed challenger,
        bytes evidence
    );

    /// @notice Emitted when a record is finalized (post challenge window for
    ///         optimistic, immediately for tee/zk/restaked).
    event RecordFinalized(bytes32 indexed recordHash, bool valid);

    /* ---------------------------- Functions ------------------------------- */

    /// @notice Register a record. Caller MUST be the validator (validatorDid
    ///         resolution is implementation-defined; e.g., DID-bound EOA).
    /// @return registered True if newly registered, false if already present.
    function registerRecord(Record calldata r) external returns (bool registered);

    /// @notice Challenge an optimistic record within its dispute window.
    function challengeRecord(bytes32 recordHash, bytes calldata evidence) external;

    /// @notice Finalize a record. For optimistic mode, this MUST be called only
    ///         after the dispute window elapses without a successful challenge.
    function finalizeRecord(bytes32 recordHash) external;

    /// @notice Look up a record.
    function getRecord(bytes32 recordHash) external view returns (Record memory);

    /// @notice True if recordHash has been finalized.
    function isFinalized(bytes32 recordHash) external view returns (bool);

    /// @notice Enumerate records for an agent (paginated).
    function recordsForAgent(bytes32 agentDid, uint256 offset, uint256 limit)
        external view returns (bytes32[] memory recordHashes);
}
