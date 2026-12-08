namespace Blanket.Core.Models;

public sealed class AppState
{
    public const int CurrentSchemaVersion = 1;

    public int SchemaVersion { get; set; } = CurrentSchemaVersion;

    public double MasterVolume { get; set; } = 0.7;

    public string Theme { get; set; } = "System";

    public Dictionary<string, SoundState> Sounds { get; set; } = [];
}
