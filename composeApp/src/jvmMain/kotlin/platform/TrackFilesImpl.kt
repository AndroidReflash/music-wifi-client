package platform

import java.io.File
import platform.interfaces.TrackFiles

class TrackFilesImpl : TrackFiles {
    override fun delete(path: String): Boolean = File(path).delete()
}
