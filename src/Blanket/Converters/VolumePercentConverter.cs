using System.Globalization;
using Microsoft.UI.Xaml.Data;

namespace Blanket.Converters;

public sealed class VolumePercentConverter : IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, string language)
    {
        var volume = value is double number ? number : 0;
        return string.Create(
            CultureInfo.CurrentCulture,
            $"{Math.Round(volume * 100, MidpointRounding.AwayFromZero):0}%");
    }

    public object ConvertBack(object value, Type targetType, object parameter, string language) =>
        throw new NotSupportedException();
}
