package platform.interfaces

/** Файлы дорожек на этой машине. Отдельно от плеера: удаление файла — не воспроизведение. */
interface TrackFiles {
    /** Удаляет файл по пути. `false` — файла нет или система не дала его тронуть. */
    fun delete(path: String): Boolean
}
