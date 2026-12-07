package dataClasses

import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * Размеры полосы сверху и того, что в ней стоит.
 *
 * Значения по умолчанию — исходные телефонные. Android передаёт свой набор с крупными кнопками,
 * десктоп — свой; отсюда полоса берёт только те числа, которые платформа не заменила.
 *
 * [fontSize] по умолчанию не задан намеренно. `Text` при `Unspecified` берёт размер из стиля,
 * а поставить сюда число значило бы менять вид на Android — сейчас размер там ниоткуда не
 * задаётся, и угадывать его нельзя.
 */
data class TopBarDimensions(
    val height: Dp = 30.dp,
    val horizontalPadding: Dp = 5.dp,
    val searchSpacing: Dp = 8.dp,
    val statusSpacing: Dp = 5.dp,
    val searchIcon: Dp = 18.dp,
    val closeIcon: Dp = 20.dp,
    val menuIcon: Dp = 20.dp,
    val statusDot: Dp = 15.dp,
    val searchFontSize: TextUnit = 14.sp,
    val fontSize: TextUnit = TextUnit.Unspecified,
    /**
     * Размер счётчика песен. Пусто — берётся [fontSize]: на десктопе счётчик растёт вместе со
     * всей полосой, а на телефоне его размер задан отдельно и не тянет за собой подпись сети.
     */
    val counterFontSize: TextUnit = TextUnit.Unspecified,
)
