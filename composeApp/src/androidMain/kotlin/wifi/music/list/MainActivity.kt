package wifi.music.list

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.ui.graphics.Color
import dispatcher.FolderPickerEffectHandler
import dispatcher.checkStoragePermission
import dispatcher.requestStoragePermission
import ui.SongsScreen

class MainActivity : ComponentActivity() {
    /** Рантайм-разрешение на старых Android: без него нельзя ни выбрать папку, ни удалить трек. */
    private val requestWritePermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        
        val check = checkStoragePermission(this@MainActivity)
        if(!check){
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                requestStoragePermission(this@MainActivity)
            } else {
                requestWritePermission.launch(Manifest.permission.WRITE_EXTERNAL_STORAGE)
            }
        }
        setContent {
            val textColor = Color.White
            val backgroundColor = Color.Black
            SongsScreen(
                textColor = textColor,
                backgroundColor = backgroundColor
            )
            FolderPickerEffectHandler(
                textColor = textColor,
                backgroundColor = backgroundColor
            )
        }
    }
}
