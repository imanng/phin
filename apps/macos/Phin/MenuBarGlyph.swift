import AppKit

enum MenuBarGlyph {
    static func image(fillLevel: Int, showsDrop: Bool) -> NSImage {
        let image = NSImage(size: NSSize(width: 18, height: 18), flipped: true) { rect in
            let scale = rect.width / 24
            let transform = NSAffineTransform()
            transform.scaleX(by: scale, yBy: scale)
            transform.concat()

            NSColor.black.setFill()
            fillPhin()
            strokeGlass()

            if fillLevel > 0 {
                fillCoffee(level: fillLevel)
            }
            if showsDrop {
                fillDrop()
            }
            return true
        }
        image.isTemplate = true
        return image
    }

    private static func fillPhin() {
        NSBezierPath(roundedRect: NSRect(x: 11, y: 2.2, width: 2, height: 1.4), xRadius: 0.5, yRadius: 0.5).fill()

        let lid = NSBezierPath()
        lid.move(to: NSPoint(x: 8.4, y: 5.6))
        lid.curve(
            to: NSPoint(x: 12, y: 3.5),
            controlPoint1: NSPoint(x: 8.4, y: 4.3),
            controlPoint2: NSPoint(x: 10, y: 3.5)
        )
        lid.curve(
            to: NSPoint(x: 15.6, y: 5.6),
            controlPoint1: NSPoint(x: 14, y: 3.5),
            controlPoint2: NSPoint(x: 15.6, y: 4.3)
        )
        lid.close()
        lid.fill()

        let chamber = NSBezierPath()
        chamber.move(to: NSPoint(x: 8.6, y: 6.5))
        chamber.line(to: NSPoint(x: 15.4, y: 6.5))
        chamber.line(to: NSPoint(x: 14.8, y: 10))
        chamber.curve(
            to: NSPoint(x: 14.35, y: 10.4),
            controlPoint1: NSPoint(x: 14.75, y: 10.4),
            controlPoint2: NSPoint(x: 14.75, y: 10.4)
        )
        chamber.line(to: NSPoint(x: 9.65, y: 10.4))
        chamber.curve(
            to: NSPoint(x: 9.2, y: 10),
            controlPoint1: NSPoint(x: 9.25, y: 10.4),
            controlPoint2: NSPoint(x: 9.25, y: 10.4)
        )
        chamber.close()
        chamber.fill()

        NSBezierPath(roundedRect: NSRect(x: 5.8, y: 11.1, width: 12.4, height: 1.5), xRadius: 0.75, yRadius: 0.75).fill()
    }

    private static func strokeGlass() {
        let glass = NSBezierPath()
        glass.move(to: NSPoint(x: 8.25, y: 14.35))
        glass.line(to: NSPoint(x: 15.75, y: 14.35))
        glass.line(to: NSPoint(x: 15.2, y: 19.8))
        glass.curve(
            to: NSPoint(x: 14.55, y: 20.35),
            controlPoint1: NSPoint(x: 15.12, y: 20.35),
            controlPoint2: NSPoint(x: 15.12, y: 20.35)
        )
        glass.line(to: NSPoint(x: 9.45, y: 20.35))
        glass.curve(
            to: NSPoint(x: 8.8, y: 19.8),
            controlPoint1: NSPoint(x: 8.88, y: 20.35),
            controlPoint2: NSPoint(x: 8.88, y: 20.35)
        )
        glass.close()
        glass.lineWidth = 1.3
        glass.lineJoinStyle = .round
        NSColor.black.setStroke()
        glass.stroke()
    }

    private static func fillCoffee(level: Int) {
        let levels: [(top: CGFloat, left: CGFloat, right: CGFloat)] = [
            (18.88, 8.71, 15.29),
            (18.06, 8.62, 15.38),
            (17.24, 8.54, 15.46),
            (16.42, 8.46, 15.54),
            (15.60, 8.38, 15.62),
        ]
        let levelIndex = min(max(level - 1, 0), levels.count - 1)
        let shape = levels[levelIndex]

        let coffee = NSBezierPath()
        coffee.move(to: NSPoint(x: shape.left, y: shape.top))
        coffee.line(to: NSPoint(x: shape.right, y: shape.top))
        coffee.line(to: NSPoint(x: 15.2, y: 19.8))
        coffee.curve(
            to: NSPoint(x: 14.55, y: 20.35),
            controlPoint1: NSPoint(x: 15.12, y: 20.35),
            controlPoint2: NSPoint(x: 15.12, y: 20.35)
        )
        coffee.line(to: NSPoint(x: 9.45, y: 20.35))
        coffee.curve(
            to: NSPoint(x: 8.8, y: 19.8),
            controlPoint1: NSPoint(x: 8.88, y: 20.35),
            controlPoint2: NSPoint(x: 8.88, y: 20.35)
        )
        coffee.close()
        coffee.fill()
    }

    private static func fillDrop() {
        let drop = NSBezierPath()
        drop.move(to: NSPoint(x: 12, y: 15.35))
        drop.curve(
            to: NSPoint(x: 12.72, y: 16.66),
            controlPoint1: NSPoint(x: 12.42, y: 15.85),
            controlPoint2: NSPoint(x: 12.72, y: 16.2)
        )
        drop.appendArc(
            withCenter: NSPoint(x: 12, y: 16.66),
            radius: 0.72,
            startAngle: 0,
            endAngle: 180,
            clockwise: false
        )
        drop.curve(
            to: NSPoint(x: 12, y: 15.35),
            controlPoint1: NSPoint(x: 11.28, y: 16.2),
            controlPoint2: NSPoint(x: 11.58, y: 15.85)
        )
        drop.close()
        drop.fill()
    }
}
