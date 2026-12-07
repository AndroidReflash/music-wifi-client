package constants

import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Величины окон поверх экрана, у которых тип `Dp`. */
sealed class DialogConstantsDp(val value: Dp) {

    /**
     * Ширина окна настроек и окна выбора папки. Она у них общая: оба открываются из одного места
     * и должны быть одного размера.
     *
     * Число подобрано под окно выбора папки, которое было первым: на телефоне это почти вся
     * ширина, на десктопе — окно, которое не закрывает собой всё.
     */
    data object Width : DialogConstantsDp(340.dp)

    /**
     * Высота окна выбора папки. Настройкам высота больше не задаётся: как и у эквалайзера, они
     * занимают столько, сколько занимает содержимое, а лишнее уходит в прокрутку.
     */
    data object Height : DialogConstantsDp(460.dp)

    /**
     * Сколько отведено самому списку внутри окна: остальное занимают заголовок и кнопки.
     * Задавать надо именно список, а не окно: у окна высота теперь своя.
     */
    data object ListHeight : DialogConstantsDp(300.dp)

    /**
     * Окно палитры: чуть просторнее, чем у десктопа на Rust, потому что на телефоне по квадрату
     * выбора цвета водят пальцем. Ширина складывается из [ColorPickerSvWidth], [ColorPickerHueWidth]
     * и отступов, поэтому менять её нужно вместе с ними.
     */
    data object ColorPickerWidth : DialogConstantsDp(340.dp)

    /** Высота окна палитры. */
    data object ColorPickerHeight : DialogConstantsDp(380.dp)

    /** Квадрат «насыщенность — яркость»: чем больше, тем точнее выбор пальцем. */
    data object ColorPickerSvWidth : DialogConstantsDp(280.dp)

    /** Высота того же квадрата. */
    data object ColorPickerSvHeight : DialogConstantsDp(200.dp)

    /** Полоса оттенка справа от квадрата. */
    data object ColorPickerHueWidth : DialogConstantsDp(28.dp)

    /** Поля внутри окна палитры. */
    data object ColorPickerPadding : DialogConstantsDp(10.dp)
}
