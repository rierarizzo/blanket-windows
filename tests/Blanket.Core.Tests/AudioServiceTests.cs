using Blanket.Core.Models;
using Blanket.Core.Services;

namespace Blanket.Core.Tests;

[TestClass]
public sealed class AudioServiceTests
{
    [TestMethod]
    public void SetSoundEnabled_MissingFile_Throws()
    {
        var directory = Path.Combine(Path.GetTempPath(), "blanket-tests", Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(directory);

        try
        {
            using var service = new AudioService(
                [new SoundDefinition("missing", "Missing", "missing.ogg", "missing.svg")],
                directory);

            Assert.ThrowsExactly<FileNotFoundException>(() => service.SetSoundEnabled("missing", true));
        }
        finally
        {
            Directory.Delete(directory, recursive: true);
        }
    }
}
