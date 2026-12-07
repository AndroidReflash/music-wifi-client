package ui.songScreenElements

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

/**
 * Подтверждение удаления трека. Ширина — кнопки «Да» и «Нет» плюс 10 по краям, высота — текст
 * с кнопками плюс 10 сверху и снизу; обе получаются из содержимого, а не задаются числом.
 */
@Composable
fun DeleteTrackDialog(
    color: Color,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    Dialog(
        onDismissRequest = { onDismiss() },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .background(Color.Black)
                .border(1.dp, Color.White)
                .padding(15.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            Text("Удалить?", color = Color.White, textAlign = TextAlign.Center)
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(20.dp)) {
                OutlinedDialogButton("Да", color, onConfirm)
                OutlinedDialogButton("Нет", color, onDismiss)
            }
        }
    }
}

@Composable
private fun OutlinedDialogButton(label: String, color: Color, onClick: () -> Unit) {
    Box(Modifier.border(1.dp, color).width(50.dp).clickable { onClick() },
        contentAlignment = Alignment.Center
    ) {
        Text(label, color = Color.White, modifier = Modifier.padding(5.dp))
    }
}
