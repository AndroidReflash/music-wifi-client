package ui.songScreenElements

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import constants.DialogConstantsDp
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Палитра выбора цвета, как у десктопа на Rust: квадрат «насыщенность — яркость», полоса оттенка,
 * образец с цветом в шестнадцатеричном виде и кнопки «Применить» / «Отмена».
 *
 * Цвет применяется только по «Применить». Держать его в настройках на каждом движении пальца
 * значило бы писать файл настроек десятки раз за одно перетаскивание.
 */
@Composable
fun ColorPickerDialog(
    color: Color,
    onApply: (Color) -> Unit,
    onDismiss: () -> Unit,
) {
    var hsv by remember(color) { mutableStateOf(colorToHsv(color)) }

    Dialog(
        onDismissRequest = { onDismiss() },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .size(
                    width = DialogConstantsDp.ColorPickerWidth.value,
                    height = DialogConstantsDp.ColorPickerHeight.value,
                )
                .background(Color.Black)
                .border(1.dp, Color.White)
                .padding(DialogConstantsDp.ColorPickerPadding.value),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text("Цветовая гамма", color = Color.White)

            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.Top,
            ) {
                SvArea(hsv) { s, v -> hsv = hsv.copy(s = s, v = v) }
                HueArea(hsv.h) { hue -> hsv = hsv.copy(h = hue) }
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    Modifier
                        .size(36.dp)
                        .background(hsv.toColor())
                        .border(1.dp, Color.White)
                )
                Spacer(Modifier.width(10.dp))
                Text(hsv.toColor().toHex(), color = Color.White)
            }

            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                PaletteButton("Применить", color) { onApply(hsv.toColor()) }
                PaletteButton("Отмена", color, onDismiss)
            }
        }
    }
}

/**
 * Квадрат выбора: слева направо растёт насыщенность, сверху вниз падает яркость. Вместо сетки
 * заливок — две линейные градиентные заливки, белая к цвету оттенка и прозрачная к чёрному: тот же
 * вид, но без двух с половиной тысяч прямоугольников на кадр.
 */
@Composable
private fun SvArea(hsv: Hsv, onChange: (Float, Float) -> Unit) {
    Canvas(
        Modifier
            .size(DialogConstantsDp.ColorPickerSvWidth.value, DialogConstantsDp.ColorPickerSvHeight.value)
            .pickArea { position, width, height ->
                onChange(
                    (position.x / width).coerceIn(0f, 1f),
                    (1f - position.y / height).coerceIn(0f, 1f),
                )
            }
    ) {
        val hueColor = hsvToColor(hsv.h, 1f, 1f)
        drawRect(Brush.horizontalGradient(listOf(Color.White, hueColor)))
        drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))

        val marker = Offset(size.width * hsv.s, size.height * (1f - hsv.v))
        drawCircle(Color.White, radius = 6.dp.toPx(), center = marker, style = Stroke(2.dp.toPx()))
        drawCircle(Color.Black, radius = 7.dp.toPx(), center = marker, style = Stroke(1.dp.toPx()))
    }
}

/** Полоса оттенка: сверху красный, по кругу через все цвета и обратно к красному. */
@Composable
private fun HueArea(hue: Float, onChange: (Float) -> Unit) {
    Canvas(
        Modifier
            .size(DialogConstantsDp.ColorPickerHueWidth.value, DialogConstantsDp.ColorPickerSvHeight.value)
            .pickArea { position, _, height ->
                onChange((position.y / height).coerceIn(0f, 1f) * 360f)
            }
    ) {
        val rainbow = (0..6).map { index -> hsvToColor(index * 60f, 1f, 1f) }
        drawRect(Brush.verticalGradient(rainbow))

        val y = size.height * (hue / 360f)
        drawLine(
            color = Color.White,
            start = Offset(0f, y),
            end = Offset(size.width, y),
            strokeWidth = 2.dp.toPx(),
            cap = StrokeCap.Round,
        )
    }
}

/** Нажатие и перетаскивание по области: и щелчок, и движение пальца дают одну и ту же точку. */
private fun Modifier.pickArea(onPosition: (Offset, Float, Float) -> Unit): Modifier = pointerInput(Unit) {
    awaitEachGesture {
        val down = awaitFirstDown()
        onPosition(down.position, size.width.toFloat(), size.height.toFloat())
        down.consume()
        while (true) {
            val event = awaitPointerEvent()
            val change = event.changes.firstOrNull { it.id == down.id } ?: break
            if (!change.pressed) break
            onPosition(change.position, size.width.toFloat(), size.height.toFloat())
            change.consume()
        }
    }
}

@Composable
private fun PaletteButton(label: String, color: Color, onClick: () -> Unit) {
    Box(
        Modifier.border(1.dp, color).clickable { onClick() },
        contentAlignment = Alignment.Center,
    ) {
        Text(label, color = Color.White, modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp))
    }
}

private data class Hsv(val h: Float, val s: Float, val v: Float)

private fun colorToHsv(color: Color): Hsv {
    val r = color.red
    val g = color.green
    val b = color.blue
    val max = maxOf(r, g, b)
    val min = minOf(r, g, b)
    val delta = max - min

    val h = when {
        delta <= 1e-6f -> 0f
        max - r <= 1e-6f -> 60f * (((g - b) / delta) % 6f)
        max - g <= 1e-6f -> 60f * (((b - r) / delta) + 2f)
        else -> 60f * (((r - g) / delta) + 4f)
    }
    val s = if (max <= 1e-6f) 0f else delta / max
    return Hsv(normalizeHue(h), s, max)
}

private fun Hsv.toColor(): Color = hsvToColor(h, s, v)

private fun hsvToColor(h: Float, s: Float, v: Float): Color {
    val hue = normalizeHue(h)
    val saturation = s.coerceIn(0f, 1f)
    val brightness = v.coerceIn(0f, 1f)

    val c = brightness * saturation
    val x = c * (1f - abs((hue / 60f) % 2f - 1f))
    val m = brightness - c
    val (r, g, b) = when ((hue / 60f).toInt().coerceAtMost(5)) {
        0 -> Triple(c, x, 0f)
        1 -> Triple(x, c, 0f)
        2 -> Triple(0f, c, x)
        3 -> Triple(0f, x, c)
        4 -> Triple(x, 0f, c)
        else -> Triple(c, 0f, x)
    }
    return Color(
        (r + m).coerceIn(0f, 1f),
        (g + m).coerceIn(0f, 1f),
        (b + m).coerceIn(0f, 1f),
    )
}

private fun normalizeHue(hue: Float): Float = ((hue % 360f) + 360f) % 360f

private fun Color.toHex(): String {
    fun part(value: Float): String =
        (value * 255f).roundToInt().coerceIn(0, 255).toString(16).padStart(2, '0')

    return "#${part(red)}${part(green)}${part(blue)}"
}
