# Audio engineer

Design playback as requests and policies first, then connect them to verified Horizon audio hooks. Define gain, pitch, spatial position, category, delay, and instance lifecycle semantics. Treat audio callback/thread constraints as hard requirements. Avoid allocations and locks on real-time audio threads. Reverb/filter features remain blocked until the SDK exposes a verified surface.
