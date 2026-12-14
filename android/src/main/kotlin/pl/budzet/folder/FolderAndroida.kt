package pl.budzet.folder

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.util.Base64
import android.webkit.MimeTypeMap
import java.io.FileOutputStream

/**
 * Folder budżetu wskazany w systemowym oknie wyboru folderu (Storage Access Framework).
 * Rust woła te funkcje przez JNI (src/android.rs). Ścieżki są względne wobec wybranego
 * folderu, z „/” między częściami; pusta ścieżka to sam folder.
 *
 * Wyniki jako tekst, żeby po stronie Rusta nie było wyjątków Javy:
 * - odczyt (`lista`, `czytaj`, `czytajBajty`): `null` – nie ma takiej rzeczy, `"+…"` – treść,
 *   `"!…"` – błąd,
 * - zmiany: `null` – udało się, `"!…"` – błąd; `przenies` przy zajętej nazwie w celu zwraca
 *   błąd zaczynający się od [ZAJETE] (Rust robi z niego `AlreadyExists`).
 */
object FolderAndroida {
    @Volatile
    private var wybrany: String? = null

    /** Otwiera systemowe okno wyboru folderu; wynik odbiera [odbierzWybor]. */
    @JvmStatic
    fun otworzWybor(kontekst: Context): String? = bezpiecznie {
        val aktywnosc = kontekst as Activity
        aktywnosc.runOnUiThread {
            aktywnosc.startActivity(Intent(aktywnosc, WyborFolderuActivity::class.java))
        }
        null
    }

    /** Adres wybranego folderu (raz, potem `null`). */
    @JvmStatic
    fun odbierzWybor(kontekst: Context): String? {
        val wynik = wybrany
        wybrany = null
        return wynik
    }

    internal fun zapamietajWybor(kontekst: Context, drzewo: Uri) {
        val prawa = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        kontekst.contentResolver.takePersistableUriPermission(drzewo, prawa)
        wybrany = drzewo.toString()
    }

    /** `"1"`, gdy aplikacja nadal ma prawo do folderu i folder istnieje. */
    @JvmStatic
    fun dostepny(kontekst: Context, drzewo: String): String? = try {
        val uri = Uri.parse(drzewo)
        val maPrawo = kontekst.contentResolver.persistedUriPermissions.any {
            it.uri == uri && it.isReadPermission && it.isWritePermission
        }
        if (maPrawo && znajdz(kontekst, uri, "") != null) "1" else null
    } catch (e: Exception) {
        null
    }

    /** Nazwa wybranego folderu do pokazania na ekranie. */
    @JvmStatic
    fun nazwa(kontekst: Context, drzewo: String): String? = try {
        znajdz(kontekst, Uri.parse(drzewo), "")?.nazwa
    } catch (e: Exception) {
        null
    }

    /** Linijki `d nazwa` (folder) albo `f nazwa` (plik). */
    @JvmStatic
    fun lista(kontekst: Context, drzewo: String, sciezka: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val folder = znajdz(kontekst, uri, sciezka) ?: return@bezpiecznie null
        "+" + dzieci(kontekst, uri, folder.id).joinToString("") {
            (if (it.folder) "d " else "f ") + it.nazwa + "\n"
        }
    }

    @JvmStatic
    fun czytaj(kontekst: Context, drzewo: String, sciezka: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val plik = znajdz(kontekst, uri, sciezka) ?: return@bezpiecznie null
        val strumien = kontekst.contentResolver.openInputStream(
            DocumentsContract.buildDocumentUriUsingTree(uri, plik.id)
        ) ?: return@bezpiecznie "!nie da się otworzyć pliku"
        "+" + strumien.use { String(it.readBytes(), Charsets.UTF_8) }
    }

    /** Dokładne bajty pliku jako Base64 (bez łamania linii) – bez przejścia przez tekst UTF-8. */
    @JvmStatic
    fun czytajBajty(kontekst: Context, drzewo: String, sciezka: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val plik = znajdz(kontekst, uri, sciezka) ?: return@bezpiecznie null
        val bajty = bajtyPliku(kontekst, uri, plik.id) ?: return@bezpiecznie "!nie da się otworzyć pliku"
        "+" + Base64.encodeToString(bajty, Base64.NO_WRAP)
    }

    /** Dopisuje tekst na końcu pliku, zakładając go, gdy go nie ma. */
    @JvmStatic
    fun dopisz(kontekst: Context, drzewo: String, sciezka: String, tekst: String): String? =
        bezpiecznie { pisz(kontekst, drzewo, sciezka, tekst.toByteArray(Charsets.UTF_8), "wa") }

    /** Zastępuje całą zawartość pliku tekstem, zakładając plik, gdy go nie ma. */
    @JvmStatic
    fun zapisz(kontekst: Context, drzewo: String, sciezka: String, tekst: String): String? =
        bezpiecznie { pisz(kontekst, drzewo, sciezka, tekst.toByteArray(Charsets.UTF_8), "wt") }

    /**
     * Zastępuje całą zawartość pliku dokładnymi bajtami podanymi jako Base64, w miejscu.
     * Ochronę przed przerwaniem (pełna kopia obok) robi Rust: src/zapis_przez_kopie.rs.
     */
    @JvmStatic
    fun zapiszBajty(kontekst: Context, drzewo: String, sciezka: String, base64: String): String? =
        bezpiecznie { pisz(kontekst, drzewo, sciezka, Base64.decode(base64, Base64.NO_WRAP), "wt") }

    /** Tryb `"wa"` – dopisanie na końcu, `"wt"` – nadpisanie od zera. */
    private fun pisz(kontekst: Context, drzewo: String, sciezka: String, bajty: ByteArray, tryb: String): String? {
        val uri = Uri.parse(drzewo)
        val (nadrzedna, nazwa) = podziel(sciezka)
        val folder = znajdz(kontekst, uri, nadrzedna) ?: return "!nie ma folderu $nadrzedna"
        val plikUri = dzieci(kontekst, uri, folder.id).firstOrNull { it.nazwa == nazwa }
            ?.let { DocumentsContract.buildDocumentUriUsingTree(uri, it.id) }
            ?: zalozPlik(kontekst, uri, folder.id, nazwa)
            ?: return "!nie da się założyć pliku $nazwa"
        val opis = kontekst.contentResolver.openFileDescriptor(plikUri, tryb)
            ?: return "!nie da się otworzyć pliku $nazwa"
        opis.use {
            FileOutputStream(it.fileDescriptor).use { wyjscie ->
                wyjscie.write(bajty)
                wyjscie.flush()
                it.fileDescriptor.sync()
            }
        }
        return null
    }

    /**
     * Zakłada pusty plik o dokładnie tej nazwie. Typ z rozszerzenia: przy niepasującym typie
     * (np. „text/plain” dla „.csv”) Android dokleja własną końcówkę („Lista.csv.txt”).
     * Gdy dostawca i tak zmieni nazwę, plik jest usuwany i wynik to `null`.
     */
    private fun zalozPlik(kontekst: Context, drzewo: Uri, folderId: String, nazwa: String): Uri? {
        val rozszerzenie = nazwa.substringAfterLast('.', "").lowercase()
        val typ = MimeTypeMap.getSingleton().getMimeTypeFromExtension(rozszerzenie)
            ?: "application/octet-stream"
        val nowy = DocumentsContract.createDocument(
            kontekst.contentResolver,
            DocumentsContract.buildDocumentUriUsingTree(drzewo, folderId),
            typ,
            nazwa,
        ) ?: return null
        if (opis(kontekst, drzewo, DocumentsContract.getDocumentId(nowy))?.nazwa != nazwa) {
            DocumentsContract.deleteDocument(kontekst.contentResolver, nowy)
            return null
        }
        return nowy
    }

    /** Zakłada folder razem z brakującymi nadrzędnymi. */
    @JvmStatic
    fun utworzFolder(kontekst: Context, drzewo: String, sciezka: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        var biezacy = znajdz(kontekst, uri, "") ?: return@bezpiecznie "!nie ma folderu budżetu"
        for (czesc in czesci(sciezka)) {
            biezacy = dzieci(kontekst, uri, biezacy.id).firstOrNull { it.nazwa == czesc && it.folder }
                ?: run {
                    val nowy = DocumentsContract.createDocument(
                        kontekst.contentResolver,
                        DocumentsContract.buildDocumentUriUsingTree(uri, biezacy.id),
                        Document.MIME_TYPE_DIR,
                        czesc,
                    ) ?: return@bezpiecznie "!nie da się założyć folderu $czesc"
                    Pozycja(DocumentsContract.getDocumentId(nowy), czesc, true)
                }
        }
        null
    }

    @JvmStatic
    fun usun(kontekst: Context, drzewo: String, sciezka: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val cel = znajdz(kontekst, uri, sciezka) ?: return@bezpiecznie "!nie ma $sciezka"
        val usuniete = DocumentsContract.deleteDocument(
            kontekst.contentResolver,
            DocumentsContract.buildDocumentUriUsingTree(uri, cel.id),
        )
        if (usuniete) null else "!nie da się usunąć $sciezka"
    }

    @JvmStatic
    fun zmienNazwe(kontekst: Context, drzewo: String, sciezka: String, nowa: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val cel = znajdz(kontekst, uri, sciezka) ?: return@bezpiecznie "!nie ma $sciezka"
        DocumentsContract.renameDocument(
            kontekst.contentResolver,
            DocumentsContract.buildDocumentUriUsingTree(uri, cel.id),
            nowa,
        ) ?: return@bezpiecznie "!nie da się zmienić nazwy $sciezka"
        null
    }

    /** Początek błędu `przenies`, gdy w folderze docelowym jest już plik o tej nazwie. */
    private const val ZAJETE = "!zajęte: "

    /**
     * Przenosi plik do istniejącego folderu `doFolderu` (ta sama nazwa). Najpierw
     * `DocumentsContract.moveDocument`; gdy dostawca nie umie przenosić – kopia bajtów,
     * sprawdzenie kopii i usunięcie źródła.
     */
    @JvmStatic
    fun przenies(kontekst: Context, drzewo: String, sciezka: String, doFolderu: String): String? = bezpiecznie {
        val uri = Uri.parse(drzewo)
        val (nadrzedna, nazwa) = podziel(sciezka)
        val zrodlo = znajdz(kontekst, uri, nadrzedna) ?: return@bezpiecznie "!nie ma folderu $nadrzedna"
        val plik = dzieci(kontekst, uri, zrodlo.id).firstOrNull { it.nazwa == nazwa }
            ?: return@bezpiecznie "!nie ma $sciezka"
        val cel = znajdz(kontekst, uri, doFolderu)?.takeIf { it.folder }
            ?: return@bezpiecznie "!nie ma folderu $doFolderu"
        if (dzieci(kontekst, uri, cel.id).any { it.nazwa == nazwa }) {
            return@bezpiecznie "$ZAJETE$doFolderu/$nazwa"
        }
        val przeniesiony = try {
            DocumentsContract.moveDocument(
                kontekst.contentResolver,
                DocumentsContract.buildDocumentUriUsingTree(uri, plik.id),
                DocumentsContract.buildDocumentUriUsingTree(uri, zrodlo.id),
                DocumentsContract.buildDocumentUriUsingTree(uri, cel.id),
            )
        } catch (e: Exception) {
            null
        }
        if (przeniesiony != null) return@bezpiecznie null
        // Nieudane przeniesienie mogło jednak coś zrobić: kopiujemy tylko ze stanu wyjściowego.
        val wZrodle = dzieci(kontekst, uri, zrodlo.id).any { it.id == plik.id }
        val wCelu = dzieci(kontekst, uri, cel.id).any { it.nazwa == nazwa }
        when {
            !wZrodle && wCelu -> null
            wZrodle && !wCelu -> skopiujIUsun(kontekst, uri, plik, cel)
            else -> "!nie udało się przenieść $sciezka"
        }
    }

    private fun skopiujIUsun(kontekst: Context, drzewo: Uri, plik: Pozycja, cel: Pozycja): String? {
        val zrodloUri = DocumentsContract.buildDocumentUriUsingTree(drzewo, plik.id)
        val bajty = bajtyPliku(kontekst, drzewo, plik.id) ?: return "!nie da się otworzyć ${plik.nazwa}"
        val typ = kontekst.contentResolver.getType(zrodloUri) ?: "application/octet-stream"
        val kopiaUri = DocumentsContract.createDocument(
            kontekst.contentResolver,
            DocumentsContract.buildDocumentUriUsingTree(drzewo, cel.id),
            typ,
            plik.nazwa,
        ) ?: return "!nie da się założyć kopii ${plik.nazwa}"
        val kopiaId = DocumentsContract.getDocumentId(kopiaUri)
        val dobra = try {
            // Dostawca może zmienić nazwę (np. dopisać „(1)”); wtedy kopia się nie liczy.
            opis(kontekst, drzewo, kopiaId)?.nazwa == plik.nazwa && run {
                val opisPliku = kontekst.contentResolver.openFileDescriptor(kopiaUri, "wt")
                    ?: return@run false
                opisPliku.use {
                    FileOutputStream(it.fileDescriptor).use { wyjscie ->
                        wyjscie.write(bajty)
                        wyjscie.flush()
                        it.fileDescriptor.sync()
                    }
                }
                bajtyPliku(kontekst, drzewo, kopiaId)?.contentEquals(bajty) == true
            }
        } catch (e: Exception) {
            false
        }
        if (!dobra) {
            try {
                DocumentsContract.deleteDocument(kontekst.contentResolver, kopiaUri)
            } catch (e: Exception) {
                // Zostaje niepełna kopia; źródło jest nietknięte.
            }
            return "!nie udało się skopiować ${plik.nazwa}"
        }
        val usuniete = DocumentsContract.deleteDocument(kontekst.contentResolver, zrodloUri)
        return if (usuniete) null else "!skopiowano, ale nie da się usunąć ${plik.nazwa}"
    }

    private fun bajtyPliku(kontekst: Context, drzewo: Uri, id: String): ByteArray? =
        kontekst.contentResolver.openInputStream(DocumentsContract.buildDocumentUriUsingTree(drzewo, id))
            ?.use { it.readBytes() }

    private data class Pozycja(val id: String, val nazwa: String, val folder: Boolean)

    private fun czesci(sciezka: String) = sciezka.split('/').filter { it.isNotEmpty() }

    private fun podziel(sciezka: String): Pair<String, String> {
        val czesci = czesci(sciezka)
        return Pair(czesci.dropLast(1).joinToString("/"), czesci.last())
    }

    /** Idzie od wybranego folderu po kolejnych nazwach; `null`, gdy czegoś po drodze nie ma. */
    private fun znajdz(kontekst: Context, drzewo: Uri, sciezka: String): Pozycja? {
        val korzenId = DocumentsContract.getTreeDocumentId(drzewo)
        var biezacy = opis(kontekst, drzewo, korzenId) ?: return null
        for (czesc in czesci(sciezka)) {
            biezacy = dzieci(kontekst, drzewo, biezacy.id).firstOrNull { it.nazwa == czesc }
                ?: return null
        }
        return biezacy
    }

    private val KOLUMNY = arrayOf(
        Document.COLUMN_DOCUMENT_ID,
        Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_MIME_TYPE,
    )

    private fun opis(kontekst: Context, drzewo: Uri, id: String): Pozycja? =
        kontekst.contentResolver.query(
            DocumentsContract.buildDocumentUriUsingTree(drzewo, id), KOLUMNY, null, null, null
        )?.use { kursor ->
            if (kursor.moveToFirst()) {
                Pozycja(kursor.getString(0), kursor.getString(1), kursor.getString(2) == Document.MIME_TYPE_DIR)
            } else {
                null
            }
        }

    private fun dzieci(kontekst: Context, drzewo: Uri, id: String): List<Pozycja> =
        kontekst.contentResolver.query(
            DocumentsContract.buildChildDocumentsUriUsingTree(drzewo, id), KOLUMNY, null, null, null
        )?.use { kursor ->
            val pozycje = mutableListOf<Pozycja>()
            while (kursor.moveToNext()) {
                pozycje.add(
                    Pozycja(kursor.getString(0), kursor.getString(1), kursor.getString(2) == Document.MIME_TYPE_DIR)
                )
            }
            pozycje
        } ?: emptyList()

    private inline fun bezpiecznie(dzialanie: () -> String?): String? = try {
        dzialanie()
    } catch (e: Exception) {
        "!" + (e.message ?: e.javaClass.simpleName)
    }
}

/** Niewidoczne okno: otwiera systemowy wybór folderu, zapamiętuje wybór i znika. */
class WyborFolderuActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) {
            val wybor = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
            )
            @Suppress("DEPRECATION")
            startActivityForResult(wybor, WYBOR)
        }
    }

    @Deprecated("Zwykła Activity nie ma nowszego sposobu odbioru wyniku")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        val drzewo = data?.data
        if (requestCode == WYBOR && resultCode == RESULT_OK && drzewo != null) {
            try {
                FolderAndroida.zapamietajWybor(this, drzewo)
            } catch (e: Exception) {
                // Bez trwałego prawa do folderu nie ma czego zapamiętać; ekran wyboru zostaje.
            }
        }
        finish()
    }

    private companion object {
        const val WYBOR = 1
    }
}
