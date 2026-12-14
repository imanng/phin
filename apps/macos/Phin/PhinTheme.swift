import SwiftUI

enum PhinTheme {
    static let accent = Color(red: 111 / 255, green: 78 / 255, blue: 55 / 255)
    static let accentText = Color(nsColor: NSColor(name: nil, dynamicProvider: { appearance in
        let bestMatch = appearance.bestMatch(from: [.darkAqua, .vibrantDark, .aqua])
        if bestMatch == .darkAqua || bestMatch == .vibrantDark {
            return NSColor(red: 212 / 255, green: 176 / 255, blue: 140 / 255, alpha: 1)
        }
        return NSColor(red: 90 / 255, green: 62 / 255, blue: 43 / 255, alpha: 1)
    }))
}
