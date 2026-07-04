# Architecture

XRBridge is divided into four layers:

1. Android app: local UI, APK picker, report viewer, install handoff.
2. Analyzer core: reads APKs and identifies compatibility signals.
3. Patch engine: applies declarative safe patch profiles.
4. Runtime research layer: future OpenXR compatibility shims where APIs have legitimate equivalents.

## Analyzer Signals

- AndroidManifest.xml exists
- native libraries under lib/*
- Unity indicators: libunity.so, UnityPlayerActivity
- Unreal indicators: libUE4.so, libUnreal.so
- OpenXR indicators: openxr strings, libopenxr_loader.so
- Meta indicators: libOVRPlugin.so, libovrplatformloader.so, com.oculus, com.meta.xr

## Compatibility Scoring

Scores are heuristic. A high score does not guarantee launch. A low score means the app likely depends on services or runtime APIs unavailable on Android XR.
