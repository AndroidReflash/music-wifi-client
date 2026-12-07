package ui.songScreenElements

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dataClasses.TrackInfo

/** Ширина области с тремя точками: 4 dp точка плюс по 12 dp отступа с боков. */
private val DeleteAreaWidth = 28.dp

@Composable
fun SongRow(
    color: Color,
    song: TrackInfo,
    isThisCurrent: Boolean,
    isLocal: Boolean,
    play: () -> Unit,
    delete: () -> Unit,
){
    Box(
        Modifier.fillMaxWidth()
        .wrapContentHeight().defaultMinSize(minHeight = 60.dp)
        .padding(4.dp)
        // Чёрная обводка снаружи цветной рамки: под списком может лежать светлая обложка, и на
        // ней светлая рамка пропадает. Отступ распределён так, что сама цветная рамка осталась
        // там же, где была, — 5 dp от края строки.
        .border(1.dp, Color.Black, RoundedCornerShape(6.dp))
        .padding(1.dp)
        .border(
            1.dp,
            if(isThisCurrent) color else Color.LightGray,
            RoundedCornerShape(5.dp)
        )
        .clickable{
            play()
        },
        contentAlignment = Alignment.Center
    ){
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // Слева та же ширина, что и под кнопкой справа: так название остаётся по центру
            // всей карточки, а не середины оставшегося места.
            if (isLocal) {
                Spacer(Modifier.width(DeleteAreaWidth))
            }
            OutlinedText(
                text = song.trackName,
                color = Color.White,
                modifier = Modifier.weight(1f),
                textModifier = Modifier.fillMaxWidth(),
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (isLocal) {
                Column(
                    modifier = Modifier
                        .width(DeleteAreaWidth)
                        .clickable { delete() }
                        .padding(vertical = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    repeat(3) {
                        Box(Modifier.size(4.dp).background(Color.White, CircleShape))
                    }
                }
            }
        }
    }
}
