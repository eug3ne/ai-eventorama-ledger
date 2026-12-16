
## Getting started

This README describes the product and its operating models. It is not
yet a complete installation guide.

For implementation, deployment, configuration, API usage, SDK
installation, and contribution instructions, consult the relevant
project documentation as those components become available.

## How it works
At a high level, an AgentLedger integration follows this flow:

1.  **Register the agent.** Create an agent identity and associate it
    with an organization, version, capabilities, and public-key
    credentials.
2.  **Capture activity.** An SDK, collector, or integration submits
    structured events from the agent runtime or the systems through
    which it acts.
3.  **Create evidence.** AgentLedger canonicalizes the event
    representation, calculates cryptographic digests, and validates or
    creates the relevant signatures and attestations.
4.  **Build a verifiable history.** Events are linked and periodically
    aggregated into Merkle structures and signed checkpoints.
5.  **Witness and anchor.** Depending on the deployment, checkpoints can
    be witnessed by independent operators and anchored to a supported
    blockchain.
6.  **Verify independently.** An auditor, customer, or external
    application checks the event, signatures, proofs, checkpoint, and
    anchor using verification data rather than relying solely on the
    original database.

### Conceptual architecture

``` text
AI agents, applications and agent frameworks
                  |
           SDKs / Collectors
                  |
          AgentLedger API
                  |
       Identity and Event Registry
                  |
       Evidence and Signing Layer
                  |
      Hash-linked Events / Merkle Trees
                  |
         Signed Checkpoints
             /       \
      Witnesses     Chain Adapters
             \       /
          Verification Layer
                  |
       Explorer / Audit / API
```

This is a conceptual view. The actual deployment may combine components
or run them as separate processes depending on scale and operational
requirements.

## Trust and data boundaries

AgentLedger is intended to make evidence verifiable without requiring
every participant to trust one central operator. That goal depends on
how data is collected, signed, witnessed, stored, and verified.

A few distinctions are important:

-   **Integrity is not truth:** A valid signature proves that a key
    signed content; it does not prove that the content accurately
    describes reality.
-   **Collection boundaries matter:** AgentLedger cannot prove that an
    event was never omitted before it entered the collection boundary.
    Instrumentation, independent collectors, sequence progression, and
    witnessed checkpoints can reduce or expose omission risks.
-   **Sensitive payloads need not be public:** Private prompts, personal
    data, credentials, and confidential business content should not be
    placed on-chain. Store only the minimum necessary evidence and use
    digests or selective disclosure where appropriate.
-   **Anchoring is not the same as finality:** An event may be accepted
    and durably stored before its checkpoint is anchored or the
    blockchain transaction reaches finality. These statuses should be
    visible and distinct.
-   **Independent operation matters:** A network with multiple nodes
    controlled by one operator is not equivalent to independent
    verification by multiple organizations.

AgentLedger should not capture private model chain-of-thought.
Integrations should record action metadata and evidence appropriate to
the audit purpose, not hidden reasoning traces.

## Technology direction

The current implementation direction is:

  -----------------------------------------------------------------------
  Area                                Technology direction
  ----------------------------------- -----------------------------------
  Backend framework                   Laravel Rust

  Primary language                    Rust

  Frontend                            Vue 3 and TypeScript

  Database                            PostgreSQL

  Distributed processing and          Selected according to framework
  supporting services                 compatibility and deployment needs

  Cryptography                        Canonical serialization, SHA-256,
                                      Ed25519 signatures, Merkle proofs

  Blockchain                          Chain-agnostic adapter
                                      architecture; initial
                                      EVM-compatible integration

  Development model                   Open-source first

  Deployment                          Self-hosted, managed cloud PaaS,
                                      and hybrid
  -----------------------------------------------------------------------

Technology choices are implementation details; the product's core
invariant remains independently verifiable, tamper-evident AI agent
action records.

## Who AgentLedger is for

-   **AI agent developers** who want to provide evidence of agent
    activity to customers and partners.
-   **Enterprises** that need auditable records of autonomous systems
    operating across internal and external services.
-   **AI platforms and SaaS providers** that want to embed
    accountability and verification into their products.
-   **Auditors and compliance teams** that need evidence they can
    independently inspect and verify.
-   **Infrastructure operators and open-source contributors** building
    decentralized verification and witness services.

## Project status and roadmap

AgentLedger is organized into three implementation phases:

1.  **Base layer --- scaffolding and packages:** Establish the Laravel
    Rust foundation, application structure, shared contracts, database
    connectivity, frontend integration, developer tooling, and CI.
2.  **Business layer --- domain packages:** Implement agent identity,
    event capture, cryptographic evidence, independent verification,
    policy and approvals, blockchain anchoring, explorer capabilities,
    and developer APIs.
3.  **Infrastructure layer --- production operations:** Add production
    scaling, resilience, key-management hardening, independent
    witnesses, observability, security controls, disaster recovery, and
    deployment automation.

The detailed phase requirements and acceptance criteria are maintained
in the separate phase PRDs.

## Design goals

AgentLedger aims to be:

-   **Open:** Designed for open-source development, inspection, and
    extension.
-   **Portable:** Deployable in customer-controlled environments or as a
    managed service.
-   **Interoperable:** Integrable with different agent runtimes,
    applications, and blockchain networks.
-   **Verifiable:** Able to produce evidence that independent clients
    can check.
-   **Modular:** Organized into domain packages with clear boundaries.
-   **Privacy-conscious:** Focused on verifiable evidence rather than
    indiscriminate collection of sensitive payloads.
-   **Resilient:** Able to accept and preserve events even when external
    anchoring services are temporarily unavailable.

# Eventorama AgentLedger

Phase 1 provides the Scaffolding, Framework Foundation and Packages with Laravel Rust, Vue 3, PostgreSQL, and local development foundation.

Phase 2 will include the business domain.

## Developer documentation

Start with [the local setup guide](docs/getting-started.md). Architecture, conventions, operations, compatibility, and acceptance checks are documented under `docs/`.

## Product overview

**Verifiable accountability infrastructure for autonomous AI agents.**

AgentLedger is an open, decentralized infrastructure layer that helps
organizations, developers, and AI platforms create independently
verifiable records of what autonomous agents do.

As AI agents increasingly interact with software, data, services, and
financial systems, it becomes important to answer practical questions:

-   Which agent performed an action?
-   What action was recorded, and when?
-   Which identity and signing key were associated with the agent?
-   Has the record been altered since it was created?
-   Can an independent party verify the evidence without trusting the
    original application or database?
-   Was the action permitted by the applicable policy, and was approval
    required?

AgentLedger is designed to make these questions answerable through
cryptographic evidence, tamper-evident event histories, independent
verification, and optional blockchain-backed checkpoints.

It is not tied to one AI framework, cloud provider, database operator,
or blockchain network. Its purpose is to provide a common accountability
and verification layer that can be integrated into different agent
runtimes and organizational environments.

------------------------------------------------------------------------

## Why AgentLedger

AI agent activity is often distributed across models, tools, APIs,
applications, and infrastructure. Logs may be fragmented, controlled by
the system that generated them, or difficult for another party to
verify.

AgentLedger provides a consistent way to capture relevant agent activity
and preserve evidence about it.

The platform is built around four product principles:

1.  **Verifiability:** Records can be checked independently using
    cryptographic proofs.
2.  **Tamper evidence:** Changes to recorded evidence can be detected
    through signatures, hash-linked records, Merkle structures, and
    signed checkpoints.
3.  **Decentralized trust:** Verification should not depend solely on
    the operator of the original application or database.
4.  **Deployment choice:** Teams can operate AgentLedger themselves or
    use a managed cloud service, while retaining a compatible evidence
    and verification model.

A cryptographic signature demonstrates that a particular key signed
particular content; it does not, by itself, prove that the underlying
statement is true. AgentLedger therefore distinguishes agent assertions
from collector, executor, and external attestations.

## What the system provides

### Agent identity and registration

Create and manage identities for AI agents independently of any
particular blockchain address. Associate agents with organizations,
public keys, versions, capabilities, credentials, and lifecycle status.
Support key rotation and revocation.

### Activity records

Capture structured records of relevant agent activity, such as:

-   Agent lifecycle and configuration changes
-   Model or tool invocations
-   Resource access or modification
-   External API calls
-   Transaction requests
-   Policy evaluations, approvals, and outcomes

Each event can include identifiers, timestamps, trace relationships,
event type, relevant content digests, collector information,
attestations, and cryptographic signatures.

### Cryptographic evidence

Create verifiable evidence using canonical serialization, cryptographic
hashes, digital signatures, hash-linked event sequences, Merkle trees,
and signed checkpoints.

This allows a verifier to check whether a record matches its
cryptographic commitment and whether it is included in a committed
history.

### Independent verification

Verify event integrity, signatures, key status, Merkle inclusion and
consistency proofs, signed checkpoints, and blockchain anchors.

The verification model is designed so that an independent verifier does
not need to trust or query the original AgentLedger application
database.

### Policy and approval records

Define policies for agent permissions, tools, APIs, resources, spending
limits, and human approvals. Record policy decisions and violations as
part of the evidence history.

Where an operation must be prevented unless it is authorized, policy
enforcement must happen before the protected action through an
enforcement gateway or integration. Recording an action after it has
happened is audit evidence, not prevention.

### Blockchain anchoring

Publish cryptographic commitments, such as Merkle roots, to supported
blockchain networks. Blockchain anchoring provides an external
timestamped commitment that can help expose later alteration or
conflicting histories.

AgentLedger is blockchain-agnostic at the product level. Applications
and agents should not need to hold blockchain wallets or tokens simply
to create and verify records. The platform can begin with an
EVM-compatible adapter and add other networks through the same adapter
model.

### Audit and exploration

Explore agent identities, versions, event histories, evidence,
verification results, checkpoints, anchors, and policy outcomes. Export
audit records and make selected proofs available for external
verification.

### Developer integration

Expose a versioned API and developer SDKs so that agent frameworks,
applications, collectors, and verification clients can integrate with
AgentLedger. The initial SDK direction includes Python and TypeScript.

------------------------------------------------------------------------

## Two operational models

AgentLedger is designed to support two ways of operating the same core
system. Both models use the same product concepts and verification
principles; they differ in who operates the infrastructure and controls
the deployment.

```{=html}
<details>
```
```{=html}
<summary>
```
`<strong>`{=html}Model 1 --- Open source and
self-hosted`</strong>`{=html}
```{=html}
</summary>
```
### Run AgentLedger in your own environment

Organizations can deploy and operate AgentLedger themselves using the
open-source codebase. This model is intended for teams that want direct
control over their infrastructure, data, keys, deployment topology, and
operational policies.

**You operate:**

-   The AgentLedger application and API
-   Event ingestion and processing workers
-   PostgreSQL and supporting infrastructure
-   Evidence and object storage
-   Cryptographic signing and key-management integrations
-   Witness services and replication, where deployed
-   Blockchain RPC and anchoring integrations
-   Monitoring, backups, upgrades, and security operations

**You control:**

-   Where the system is deployed
-   Which data is retained and for how long
-   Which signing and key-management systems are used
-   Which blockchain networks are enabled
-   Which organizations and agents can access the deployment
-   Whether the deployment is private, public-facing, or part of a
    hybrid network

**Typical use cases:**

-   Enterprises with strict data residency or compliance requirements
-   AI infrastructure providers embedding accountability into their own
    platform
-   Research institutions and public-sector organizations
-   Developers who want to inspect, extend, and contribute to the
    implementation
-   Organizations that require their own operational control over
    evidence collection and storage

**Operational responsibility:** The deploying organization is
responsible for infrastructure availability, upgrades, security,
backups, key management, and operating any witness or anchoring
components it chooses to run.

```{=html}
</details>
```
```{=html}
<details>
```
```{=html}
<summary>
```
`<strong>`{=html}Model 2 --- AgentLedger Cloud (PaaS)`</strong>`{=html}
```{=html}
</summary>
```
### Use AgentLedger as a managed cloud service

AgentLedger Cloud provides a managed platform for teams that want to
integrate agent accountability without operating the full infrastructure
themselves.

Developers connect their agents and applications to the hosted API and
use the platform to register agents, submit activity records, retrieve
evidence, and verify histories.

**AgentLedger operates:**

-   The managed application and API
-   Event ingestion and processing
-   Managed database and evidence storage
-   Cryptographic evidence processing
-   Checkpoint creation and anchoring workflows
-   Platform monitoring, availability, maintenance, and upgrades
-   Managed verification and developer-facing services

**Customers control:**

-   Their organizations, agents, credentials, and access permissions
-   Which agent events they submit
-   Their integration and retention configuration, subject to the
    service plan
-   Their policy and approval configuration
-   Which evidence they share with auditors, customers, or other
    verifiers
-   Whether they use additional customer-managed collectors, keys, or
    storage integrations where supported

**Typical use cases:**

-   Startups integrating accountability into AI products
-   Agent developers who want a ready-to-use API
-   SaaS platforms that need verifiable agent activity
-   Teams that want to validate a product idea before operating their
    own deployment
-   Organizations that prefer a managed service for day-to-day
    operations

**Operational responsibility:** AgentLedger operates the managed
service. Customers remain responsible for the correctness of their
integrations, the actions their agents perform, and the security of
credentials and systems under their control.

```{=html}
</details>
```
### At a glance

  -----------------------------------------------------------------------
  Dimension               Open source /           AgentLedger Cloud /
                          self-hosted             PaaS
  ----------------------- ----------------------- -----------------------
  Infrastructure operator Customer or community   AgentLedger
                          operator

  Deployment              Customer-controlled     Managed cloud
                          environment

  Data and storage        Direct customer control Managed under service
  control                                         configuration and terms

  Upgrades and            Customer-managed        AgentLedger-managed
  maintenance

  Key management          Customer-selected       Managed options, with
                          integrations            customer-managed
                                                  options where supported

  Customization           Source-level            Configuration and
                          customization           supported integrations

  Scaling and             Customer-operated       Managed service
  availability

  Best suited for         Control, customization, Fast integration and
                          sovereignty             reduced operations
  -----------------------------------------------------------------------

The two models are not separate products. They are operational choices
built around a shared protocol, compatible APIs, and independently
verifiable evidence.

## Hybrid operation

The two models can also be combined.

For example, an organization may run its own collectors and retain
sensitive event payloads in customer-controlled storage while using
AgentLedger Cloud for selected verification, coordination, or anchoring
services. Another organization may use the managed service for
development and later move to a self-hosted deployment.

The intended long-term direction is to support customer-owned evidence
collection and storage alongside a broader verification network. The
exact division of responsibilities depends on the deployment and
integrations in use.

------------------------------------------------------------------------



## Contributing

AgentLedger is intended to follow an open-source-first development
approach. Contributions should preserve the core invariant: **agent
action records must be independently verifiable and tamper-evident**.

When proposing changes, consider:

-   Whether the change preserves independent verification
-   Whether it introduces trust in a single operator or service
-   How keys, signatures, and protocol versions are handled
-   Whether sensitive information is exposed unnecessarily
-   Whether the feature works across self-hosted and managed deployments
-   Whether protocol behavior is covered by deterministic tests and
    verification vectors

Contribution guidelines, licensing, security reporting, and the
development setup should be documented in the repository before
accepting external contributions.

------------------------------------------------------------------------

**AgentLedger --- verifiable accountability for autonomous AI.**
# Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
