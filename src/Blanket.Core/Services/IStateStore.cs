using Blanket.Core.Models;

namespace Blanket.Core.Services;

public interface IStateStore
{
    AppState Load();

    void Save(AppState state);
}
