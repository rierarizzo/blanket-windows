using Blanket.Core.Models;

namespace Blanket.Core;

public static class BuiltInSounds
{
    public static IReadOnlyList<SoundDefinition> All { get; } =
    [
        new("birds", "Birds", "birds.ogg", "blanket-birds-symbolic.svg"),
        new("boat", "Boat", "boat.ogg", "blanket-boat-symbolic.svg"),
        new("city", "City", "city.ogg", "blanket-city-symbolic.svg"),
        new("coffee-shop", "Coffee Shop", "coffee-shop.ogg", "blanket-coffee-shop-symbolic.svg"),
        new("fireplace", "Fireplace", "fireplace.ogg", "blanket-fireplace-symbolic.svg"),
        new("pink-noise", "Pink Noise", "pink-noise.ogg", "blanket-pink-noise-symbolic.svg"),
        new("rain", "Rain", "rain.ogg", "blanket-rain-symbolic.svg"),
        new("summer-night", "Summer Night", "summer-night.ogg", "blanket-summer-night-symbolic.svg"),
        new("storm", "Storm", "storm.ogg", "blanket-storm-symbolic.svg"),
        new("stream", "Stream", "stream.ogg", "blanket-stream-symbolic.svg"),
        new("train", "Train", "train.ogg", "blanket-train-symbolic.svg"),
        new("waves", "Waves", "waves.ogg", "blanket-waves-symbolic.svg"),
        new("white-noise", "White Noise", "white-noise.ogg", "blanket-white-noise-symbolic.svg"),
        new("wind", "Wind", "wind.ogg", "blanket-wind-symbolic.svg")
    ];
}
