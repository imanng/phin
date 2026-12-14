First slice-01 attempt before the macOS 27 SleepDisabled parser fix.
The helper applied pmset disablesleep successfully, but the spike only parsed the legacy
lowercase disablesleep key. macOS 27 reports the setting as SleepDisabled, so verification
incorrectly failed and the helper restored the setting as designed.
