# XRBridge

XRBridge is an open-source Android XR compatibility framework focused on analyzing legitimately owned XR APKs, applying safe manifest/profile patches, and producing clear compatibility diagnostics.

XRBridge does not bypass DRM, entitlement checks, platform licensing, paid app verification, or account services.

## Goals

- Analyze XR APKs for engine/runtime dependencies
- Detect Unity, Unreal, OpenXR, Meta XR SDK, Oculus Platform SDK, Vulkan/OpenGL, and native libraries
- Generate a compatibility score and detailed report
- Apply safe Android XR manifest profiles where appropriate
- Capture install/launch diagnostics
- Evolve toward a lawful OpenXR-focused compatibility layer

## Repository Layout

```text
android-app/          Android front-end
analyzer/             Rust APK analyzer library and CLI
patch-engine/         Rust profile and manifest patch engine
runtime/              Future native compatibility shims
plugins/              Engine/runtime detection plugins
profiles/             Declarative patch profiles
docs/                 Architecture and roadmap
compatibility-db/     Community compatibility reports
tools/                Helper scripts
```

## Current Milestone: v0.1 Analyzer

Initial deliverable:

- Open APK
- Parse APK structure
- List manifest presence and native libraries
- Detect common XR indicators
- Generate JSON compatibility report

## Safety Boundaries

XRBridge may report that an app depends on Meta services, entitlement, IAP, cloud save, avatars, social APIs, or other proprietary services. It will not patch around or bypass those systems.
