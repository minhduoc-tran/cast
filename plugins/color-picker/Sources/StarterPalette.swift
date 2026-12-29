/// A color chart shown under the saved colors: one hue per column, light to dark.
/// Its colors never enter the user's history until explicitly saved.
enum StarterPalette {
    static let columns = 10
    static let first = colors[27]

    static let colors: [ColorValue] = {
        let hues = [25, 50, 85, 130, 160, 200, 250, 290, 345]
        let shades = [(gray: 96, light: 90, chroma: 0.06), (gray: 80, light: 80, chroma: 0.12),
                      (gray: 60, light: 67, chroma: 0.19), (gray: 38, light: 51, chroma: 0.16),
                      (gray: 20, light: 35, chroma: 0.10)]
        return shades.flatMap { shade in
            ["oklch(\(shade.gray)% 0 0)"] + hues.map { "oklch(\(shade.light)% \(shade.chroma) \($0))" }
        }.compactMap(ColorValue.parse)
    }()
}
