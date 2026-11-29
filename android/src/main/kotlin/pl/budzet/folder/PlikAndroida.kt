package pl.budzet.folder

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.util.Base64

/**
 * Pojedynczy plik spoza folderu budżetu: wybrany w systemowym oknie wyboru pliku.
 * Rust odbiera wynik raz (`odbierz…`), jako tekst:
 * `null` – nic nowego, `"-"` – okno zamknięte bez wyboru, `"!…"` – błąd,
 * `"+nazwa\nBase64"` – nazwa pliku i jego dokładne bajty.
 */
object PlikAndroida {
    @Volatile
    private var wybrany: String? = null

    @Volatile
    private var udostepniony: String? = null

    /** Otwiera systemowe okno wyboru pliku; wynik odbiera [odbierzWybrany]. */
    @JvmStatic
    fun otworzWyborPliku(kontekst: Context): String? = try {
        val aktywnosc = kontekst as Activity
        aktywnosc.runOnUiThread {
            aktywnosc.startActivity(Intent(aktywnosc, WyborPlikuActivity::class.java))
        }
        null
    } catch (e: Exception) {
        "!" + (e.message ?: e.javaClass.simpleName)
    }

    @JvmStatic
    fun odbierzWybrany(kontekst: Context): String? {
        val wynik = wybrany
        wybrany = null
        return wynik
    }

    internal fun zapamietajWybrany(wynik: String) {
        wybrany = wynik
    }

    /** Plik z „Udostępnij → Budżet” (raz, potem `null`); czeka, aż ekran główny go odbierze. */
    @JvmStatic
    fun odbierzUdostepniony(kontekst: Context): String? {
        val wynik = udostepniony
        udostepniony = null
        return wynik
    }

    internal fun zapamietajUdostepniony(wynik: String) {
        udostepniony = wynik
    }

    /** Nazwa i bajty pliku w formacie odbioru (`"+nazwa\nBase64"` albo `"!…"`). */
    internal fun odczytaj(kontekst: Context, uri: Uri): String = try {
        val nazwa = kontekst.contentResolver.query(
            uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null
        )?.use { kursor -> if (kursor.moveToFirst()) kursor.getString(0) else null }
            ?: uri.lastPathSegment?.substringAfterLast('/')
            ?: ""
        val bajty = kontekst.contentResolver.openInputStream(uri)?.use { it.readBytes() }
        if (bajty == null) {
            "!nie da się otworzyć pliku"
        } else {
            "+" + nazwa.replace('\n', ' ') + "\n" + Base64.encodeToString(bajty, Base64.NO_WRAP)
        }
    } catch (e: Exception) {
        "!" + (e.message ?: e.javaClass.simpleName)
    }
}

/**
 * Niewidoczne okno z listy „Udostępnij”: odczytuje udostępniony plik, otwiera Budżet
 * (istniejące okno wraca na wierzch) i znika. Ekran główny odbiera plik po powrocie.
 */
class UdostepnijActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) {
            @Suppress("DEPRECATION")
            val uri = if (intent?.action == Intent.ACTION_SEND) {
                intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
            } else {
                null
            }
            PlikAndroida.zapamietajUdostepniony(
                if (uri != null) PlikAndroida.odczytaj(this, uri) else "!brak pliku"
            )
            packageManager.getLaunchIntentForPackage(packageName)?.let { budzet ->
                startActivity(budzet.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
        }
        finish()
    }
}

/** Niewidoczne okno: otwiera systemowy wybór pliku, odczytuje wybrany plik i znika. */
class WyborPlikuActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) {
            // Bez filtra typów: Pobrane podają CSV z banku różnie (text/csv, octet-stream…);
            // plik, który nie jest wyciągiem, odrzuca dopiero czytnik.
            val wybor = Intent(Intent.ACTION_OPEN_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType("*/*")
            @Suppress("DEPRECATION")
            startActivityForResult(wybor, WYBOR)
        }
    }

    @Deprecated("Zwykła Activity nie ma nowszego sposobu odbioru wyniku")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == WYBOR) {
            val uri = data?.data
            PlikAndroida.zapamietajWybrany(
                if (resultCode == RESULT_OK && uri != null) PlikAndroida.odczytaj(this, uri) else "-"
            )
        }
        finish()
    }

    private companion object {
        const val WYBOR = 1
    }
}
