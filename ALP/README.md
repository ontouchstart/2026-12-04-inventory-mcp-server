# ALP Style Guide (AI Literate Programming)

## The Manifesto
ALP is a standard for Human-Computer Interaction (HCI) designed for the age of AI-augmented synthesis. It asserts that **Code is the Data (Source of Truth)**, while **Explanation is the Content (Justification of Intent).**

We recognize that AI is a master of **Syntax** (generating valid structure) but requires human guidance to ensure **Semantics** (correct meaning). ALP is a protocol for **Triangulating Truth**: ensuring that the machine-executable "Type" perfectly mirrors the human-centric "Domain." 

**Technical Debt and Code Bloat are symptoms of "Mapping Errors"—where the Source (Type) has drifted away from the Justification (Domain).** ALP eliminates this by ensuring that the "Why" is never buried inside the "How," and that every line of Source can be mapped back to a specific human need.

---

## Core Principles

### 1. Source as Primary Truth (Data)
- **Rule**: The source code is the primary artifact. The explanation is the secondary artifact.
- **Reason**: Software is executed by machines (Data), but understood by humans (Content). The code must be the "Anchor of Reality." If the code and the explanation disagree, the code is the only truth that matters.

### 2. Semantic Integrity (The Bridge)
- **Rule**: Do not write code that the AI cannot explain or the human cannot understand.
- **Constraint**: Code is **Syntax**. The "What, How, Why" triad is **Semantics**. If a block of code requires dense internal comments to be understood, it is a failure of the source. The code must be a pure expression of the logic.

### 3. Signal Maximization (Zero Noise)
- **Rule**: No comments (`//`, `/* */`, `#`) within code blocks.
- **Reason**: Comments are "noise" that creates entropy. We move all "Literacy" out of the source and into the explanation block. This keeps the source "pure" for the machine and the "narrative" clear for the human.

### 4. Domain-Type Alignment
- **Rule**: The **Type** (the technical constraint/machine logic) must perfectly mirror the **Domain** (the conceptual space/human need).
- **Type**: The "How it is built" (e.g., memory, syntax, structure).
- **Domain**: The "What it is for" (e.g., banking rules, user flows, mathematical truths).
- **Action**: Avoid **Primitive Obsession**. Do not use generic types (strings, ints) to represent complex Domain concepts. The code architecture must reflect the actual business rules of the problem space, not just the most convenient way to write a function.

### 5. Architectural Equilibrium (The Hierarchy)
- **Rule**: Choose the level of abstraction that best serves the Domain.
- **The Spectrum**:
    *   **Platform**: Use when the "How" is a **Commodity**. (Outsource the "How" entirely to focus on "Why").
    *   **Framework**: Use when the "How" is a **Pattern**. (Use standardized structures to skip mechanical justification).
    *   **Bespoke**: Use when the "Why" is a **Differentiation**. (Build a custom toolchain for unique, non-standard problems).
- **Action**: Avoid **Mapping Errors** by not using a "Bespoke" toolchain for a "Pattern" problem, and not using a "Framework" for a "Commodity" problem.

### 6. Supply Chain & Security Integrity
- **Rule**: Dependencies are external "Types." Dependency Hell is a conflict of these Types; a CVE is a Domain Violation hidden within them.
- **Action**: Every dependency must have a **Why** (Domain Justification). If a library cannot be mapped to a specific human need, it is **Bloat**.
- **Security**: Use the "What, How, Why" triad to perform **Reachability Analysis**. A CVE is only a threat if the "Source" actually reaches the vulnerable "Type" within the "Domain" workflow.

### 7. Atomic Digestibility
- **Rule**: Every code block must be a complete, standalone unit of truth.
- **Action**: Provide copy-pasteable files. Each block should be a self-contained "truth" of the system, minimizing the cognitive load for the human and the context-window noise for the AI.

### 8. Creative Synthesis
- **Rule**: Humans provide the **Intent** (Creation); AI provides the **Implementation** (Synthesis).
- **Action**: The human’s role is to curate the AI’s synthesis. The "What, How, Why" triad is the interface where human creativity meets AI synthesis.

---

## The ALP Structure

Every contribution must follow this structure:

--- File: [Path/To/File] ---
```[language]
[Code block with zero comments]
```
**[File Name]**
- **What**: [The **Domain**—Summary of the problem this source solves]
- **How**: [The **Syntax**—Mechanical justification of the logic/flow]
- **Why**: [The **Semantics**—Rationale for this specific implementation over alternatives]

---

## Workflow for AI Agents
1. **Identify Domain**: Analyze the user's intent to map the problem space (The "Why").
2. **Select Abstraction**: Determine if the solution requires a **Platform**, **Framework**, or **Bespoke** approach based on the "Commodity vs. Pattern vs. Differentiation" scale.
3. **Synthesize Source**: Produce the clean, comment-free code block (The "How").
4. **Provide Content**: Construct the "What, How, Why" triad (The "What").
5. **Self-Audit**: If the agent cannot clearly explain a line of the generated source, it must rewrite that source to be simpler (Reducing "Mapping Errors").
6. **Verification**: Ensure the source passes all existing tests.

## Workflow for Humans
1. **Validate Domain**: Read the "What" to ensure the AI understood the intent.
2. **Verify Abstraction**: Ensure the AI chose the correct balance (Platform/Framework/Bespoke) for the problem.
3. **Verify Semantics**: Read the "How" and "Why" to ensure the logic matches the requirement.
4. **Audit Source**: Read the code block to ensure it is clean, executable, and free of "Primitive Obsession."
5. **Execute**: Copy and paste the code block directly into the project.
6. **Test**: Run the test suite to confirm the source is correct.

