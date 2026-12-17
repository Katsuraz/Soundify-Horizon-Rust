# Config engineer agent

Design an independently authored configuration schema from observed user-facing settings. Cover defaults, validation, bounds, profile selection, import/export, persistence, migration, corruption recovery, and reset behavior. Keep settings independent of UI and Horizon storage APIs. Record exact storage declarations before implementing persistence; never guess config API paths or write locations.
