import Foundation

private func machTimeMilliseconds(_ ticks: UInt64) -> UInt64 {
    var timebase = mach_timebase_info()
    mach_timebase_info(&timebase)

    let numerator = UInt64(timebase.numer)
    let denominator = UInt64(timebase.denom)
    let (overflow, product) = ticks.multipliedFullWidth(by: numerator)
    guard overflow == 0 else {
        return UInt64.max / 1_000_000
    }
    return product / denominator / 1_000_000
}

enum ContinuousClock {
    static func nowMilliseconds() -> UInt64 {
        machTimeMilliseconds(mach_continuous_time())
    }
}

enum AbsoluteClock {
    static func nowMilliseconds() -> UInt64 {
        machTimeMilliseconds(mach_absolute_time())
    }
}
