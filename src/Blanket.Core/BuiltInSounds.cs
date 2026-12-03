using Blanket.Core.Models;

namespace Blanket.Core;

public static class BuiltInSounds
{
    public static IReadOnlyList<SoundDefinition> All { get; } =
    [
        new("rain", "Rain", "rain.ogg", "\uE753"),
        new("fireplace", "Fireplace", "fireplace.ogg", "\uE80F"),
        new("wind", "Wind", "wind.ogg", "\uEBE6")
    ];
}
