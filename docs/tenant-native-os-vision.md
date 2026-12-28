# AttoOS: tenant-native, actor-native operating system

Status: architectural vision and proposed requirements, not implemented guarantees.

## Thesis
The primary application-facing abstractions are TenantVMs and actors, not Unix processes and threads. A process is an execution vessel; a thread is an execution carrier. A tenant is an administrative identity; a principal is a user or service identity. A TenantVM is a protected execution environment. An actor is a unit of computation and concurrency; its heap is a unit of memory ownership and deterministic reclamation, never a substitute for a TenantVM.

## Independent boundaries
Separate administrative ownership, security protection, fault containment, address spaces, memory ownership, scheduling and persistence. One process may host multiple TenantVMs; one logical TenantVM may attach multiple processes, each with independent fault containment and address spaces. Membership does not confer unrestricted memory access. Actors are peers, not containers for other actors; supervisors organize lifecycle. Actor guest execution is exclusive per actor turn, while actors and supervisors may run concurrently across cores. Execution carriers may change between turns.

## Hosted to native
1. Linux-hosted virtual OS: OresVM hosts ores-scheduler and the application-facing environment. Use Linux namespaces, cgroups, process isolation, mediated I/O and qualified software/hardware compartments. A shared native address space alone is not a security boundary.
2. KVM guest: boot an independent AttoOS kernel on virtual hardware. Implement page tables, capability tables, domain switching, interrupts, scheduling, fault handling and VirtIO. Linux remains the host, not the guest's application ABI.
3. Bare metal: replace virtual hardware adapters with UEFI boot, physical memory management, interrupt controllers, timers, IOMMU and device drivers. Retain hosted and guest targets for portability.
The shared Atto platform ABI and replaceable platform abstraction layer preserve source semantics across targets; binary compatibility is a separate qualification goal. Full AOT, zero-GC-capable execution and stackless continuations remain requirements. OresVM is not an interpreter; JIT is reserved for permitted optimization/instrumentation.

## Kernel model
Proposed independent objects: Tenant, Principal, TenantVM, ProtectionDomain, AddressSpace, ExecutionContext, ExecutionCarrier, FaultDomain, Capability, MemoryObject, ResourceBudget, EventQueue and DeviceContext. Actors and heaps are runtime objects with kernel-backed enforcement where required. POSIX processes may eventually be compatibility compositions rather than native primitives.

Every privileged operation uses an unforgeable active domain and principal context, checked against tenant, actor and delegated authority. Domain switching must atomically establish memory permissions, credentials and accounting; scrub or isolate residual state. Capability delegation attenuates authority; revocation, handle generations and in-flight operations need explicit semantics. Files, network, secrets, storage and devices require mediated access. Hierarchical budgets cover CPU, memory, I/O and GPU; shared service costs must be attributed. Protect against confused deputies, native FFI escapes, unauthorized protection-register changes, DMA, resource exhaustion and stale handles. Side channels and shared runtime failures require explicit threat models; stronger process/VM isolation remains available. MPK alone is insufficient for arbitrary hostile native code.

## Lifecycle and distribution
TenantVM identity is independent of PID and may survive replacement of all attached processes through durable recovery. Define attach/detach, suspend, checkpoint, hibernate, resume, migrate and terminate with fencing, crash recovery, revocation and resource cleanup. Atto Fabric connects local TenantVM instances under a distributed tenant identity; network partitions and partial failures remain explicit. Do not imply a transparent distributed shared address space. Migration revalidates capabilities and destination policy; never duplicate exclusive actor execution authority.

## Proposed ownership
AttoOS owns native kernel and hardware enforcement; OresVM owns portable runtime hosting; ores-scheduler owns actor scheduling; Volucro supplies tenant virtualization/isolation mechanisms; Atto Theatre supplies supervision and hosting; Atto Fabric supplies distributed placement and routing. AttoSpec and the shared ABI define portable contracts, and platform conformance qualifies implementations. Exact interface ownership requires cross-project review.

## Qualification roadmap
- P0: define object model, threat model, capability ABI, platform abstraction and backend guarantee matrix.
- P0: hosted prototype with two tenants in one process and one tenant spanning two processes; test unauthorized memory, file, network and capability access, aggregate quotas and process failure.
- P0: boot KVM guest, implement protection contexts and run real AOT Atto actors; test domain switching, cancellation, revocation, cleanup and single/multithread parity.
- P0: formalize noninterference under stated assumptions, authority attenuation, exclusive actor execution, lifecycle and accounting invariants; run adversarial conformance.
- P1: VirtIO, durable migration, recovery, benchmarks and bare-metal boot; qualify hardware and side-channel profiles separately.
- P2: POSIX compatibility and broader hardware support.

Report VERIFIED, PARTIAL, FAILED, NOT_EXECUTED, UNSUPPORTED or NOT_IMPLEMENTED per target and guarantee. Never silently downgrade isolation.

## Prior art
[Inferno](https://inferno-os.org/inferno/man/1/0intro.html) demonstrates hosted and native OS deployment with a common application interface. Atto adopts the portability strategy, not its virtual instruction execution model. Further research: Mach, seL4, CHERI, Singularity, FlexOS and KVM.

## Documentation map
Keep this organization-level vision canonical. Link it from the organization profile, kernel architecture docs, Volucro and OresVM design docs, AttoSpec, shared ABI, platform conformance, formal verification, Atto Fabric and the public Atto website. Derive normative contracts and tests rather than duplicating the vision verbatim.
