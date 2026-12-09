using Blanket.Core.Models;
using Blanket.Core.Services;

namespace Blanket.Core.Tests;

[TestClass]
public sealed class JsonStateStoreTests
{
    [TestMethod]
    public void SaveAndLoad_RoundTripsState()
    {
        var directory = Path.Combine(Path.GetTempPath(), "blanket-tests", Guid.NewGuid().ToString("N"));
        var path = Path.Combine(directory, "state.json");

        try
        {
            var store = new JsonStateStore(path);
            store.Save(new AppState
            {
                MasterVolume = 0.42,
                Theme = "Dark",
                Sounds = new Dictionary<string, SoundState>
                {
                    ["rain"] = new() { IsEnabled = true, Volume = 0.65 }
                }
            });

            var loaded = new JsonStateStore(path).Load();

            Assert.AreEqual(AppState.CurrentSchemaVersion, loaded.SchemaVersion);
            Assert.AreEqual(0.42, loaded.MasterVolume, 0.0001);
            Assert.AreEqual("Dark", loaded.Theme);
            Assert.IsTrue(loaded.Sounds["rain"].IsEnabled);
            Assert.AreEqual(0.65, loaded.Sounds["rain"].Volume, 0.0001);
            Assert.AreEqual(0, Directory.GetFiles(directory, "*.tmp").Length);
        }
        finally
        {
            if (Directory.Exists(directory))
            {
                Directory.Delete(directory, recursive: true);
            }
        }
    }

    [TestMethod]
    public void Load_InvalidJson_ReturnsDefaults()
    {
        var directory = Path.Combine(Path.GetTempPath(), "blanket-tests", Guid.NewGuid().ToString("N"));
        var path = Path.Combine(directory, "state.json");

        try
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, "this is not json");

            var loaded = new JsonStateStore(path).Load();

            Assert.AreEqual(AppState.CurrentSchemaVersion, loaded.SchemaVersion);
            Assert.AreEqual(0.7, loaded.MasterVolume, 0.0001);
            Assert.AreEqual(0, loaded.Sounds.Count);
        }
        finally
        {
            if (Directory.Exists(directory))
            {
                Directory.Delete(directory, recursive: true);
            }
        }
    }

    [TestMethod]
    public void Load_NullSounds_ReturnsDefaults()
    {
        var directory = Path.Combine(Path.GetTempPath(), "blanket-tests", Guid.NewGuid().ToString("N"));
        var path = Path.Combine(directory, "state.json");

        try
        {
            Directory.CreateDirectory(directory);
            File.WriteAllText(path, """{"schemaVersion":1,"masterVolume":0.3,"sounds":null}""");

            var loaded = new JsonStateStore(path).Load();

            Assert.AreEqual(0.7, loaded.MasterVolume, 0.0001);
            Assert.AreEqual(0, loaded.Sounds.Count);
        }
        finally
        {
            if (Directory.Exists(directory))
            {
                Directory.Delete(directory, recursive: true);
            }
        }
    }
}
