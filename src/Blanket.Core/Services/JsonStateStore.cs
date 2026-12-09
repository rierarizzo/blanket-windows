using System.Text.Json;
using Blanket.Core.Models;

namespace Blanket.Core.Services;

public sealed class JsonStateStore(string filePath) : IStateStore
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        WriteIndented = true
    };

    private readonly Lock _sync = new();
    private readonly string _filePath = string.IsNullOrWhiteSpace(filePath)
        ? throw new ArgumentException("A state file path is required.", nameof(filePath))
        : filePath;

    public AppState Load()
    {
        lock (_sync)
        {
            if (!File.Exists(_filePath))
            {
                return new AppState();
            }

            try
            {
                var state = JsonSerializer.Deserialize<AppState>(File.ReadAllText(_filePath), JsonOptions);
                return state is null || state.SchemaVersion != AppState.CurrentSchemaVersion || state.Sounds is null
                    ? new AppState()
                    : state;
            }
            catch (JsonException)
            {
                return new AppState();
            }
            catch (IOException)
            {
                return new AppState();
            }
        }
    }

    public void Save(AppState state)
    {
        ArgumentNullException.ThrowIfNull(state);

        lock (_sync)
        {
            var directory = Path.GetDirectoryName(_filePath);
            if (!string.IsNullOrEmpty(directory))
            {
                Directory.CreateDirectory(directory);
            }

            // Unique per save: separate store instances (another app instance) must not share a temp file.
            var temporaryPath = $"{_filePath}.{Guid.NewGuid():N}.tmp";
            try
            {
                File.WriteAllText(temporaryPath, JsonSerializer.Serialize(state, JsonOptions));
                File.Move(temporaryPath, _filePath, overwrite: true);
            }
            finally
            {
                File.Delete(temporaryPath);
            }
        }
    }
}
