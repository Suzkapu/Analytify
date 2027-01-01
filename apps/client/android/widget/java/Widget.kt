package dev.dioxus.main

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Shader
import android.os.Build
import android.os.Bundle
import android.util.SizeF
import android.view.View
import android.widget.RemoteViews
import java.io.File
import net.dynv6.analytify.R
import org.json.JSONArray
import org.json.JSONObject

// Android draws a widget without the app and can only start a class like this one. What it shows and
// how that changes with the size is decided in Rust, in crates/features/widget. The app leaves the
// result in a folder, and this class only draws it.
class Widget : AppWidgetProvider() {
    override fun onReceive(context: Context, intent: Intent) {
        // The app sends no action when there is something new.
        if (intent.action == null) redraw(context) else super.onReceive(context, intent)
    }

    override fun onUpdate(context: Context, widgets: AppWidgetManager, ids: IntArray) = redraw(context)

    override fun onAppWidgetOptionsChanged(context: Context, widgets: AppWidgetManager, id: Int, size: Bundle) =
        redraw(context)

    override fun onDisabled(context: Context) {
        placed(context).delete()
    }

    private fun redraw(context: Context) {
        val widgets = AppWidgetManager.getInstance(context)
        val ids = widgets.getAppWidgetIds(ComponentName(context, Widget::class.java))
        if (ids.isEmpty()) return
        placed(context).createNewFile()
        val drawing = try {
            Drawing(context)
        } catch (_: Exception) {
            // Nothing is there before the first sign-in and after signing out.
            null
        }
        for (id in ids) {
            val views = try {
                drawing?.views(size(context, widgets, id))
            } catch (_: Exception) {
                null
            }
            widgets.updateAppWidget(id, views ?: empty(context, size(context, widgets, id)))
        }
    }

    private fun empty(context: Context, place: SizeF): RemoteViews {
        val views = RemoteViews(context.packageName, R.layout.widget_empty)
        // One column has no room for a sentence. A screen reader still gets it from the logo.
        views.setViewVisibility(R.id.widget_title, if (place.width < 100) View.GONE else View.VISIBLE)
        opensApp(context, views)
        return views
    }

    private fun size(context: Context, widgets: AppWidgetManager, id: Int): SizeF {
        val place = widgets.getAppWidgetOptions(id)
        val upright = context.resources.configuration.orientation != Configuration.ORIENTATION_LANDSCAPE
        val width = if (upright) AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH else AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH
        val height = if (upright) AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT else AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT
        return SizeF(place.getInt(width).toFloat(), place.getInt(height).toFloat())
    }

    // Tells the app that its lists are wanted here.
    private fun placed(context: Context) = File(context.filesDir, "widget-placed")
}

private fun opensApp(context: Context, views: RemoteViews) {
    val app = Intent(context, MainActivity::class.java)
        .setAction(Intent.ACTION_MAIN)
        .addCategory(Intent.CATEGORY_LAUNCHER)
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    val open = PendingIntent.getActivity(context, 0, app, PendingIntent.FLAG_IMMUTABLE)
    views.setOnClickPendingIntent(android.R.id.background, open)
}

// More sizes at once are refused by Android.
private const val MOST = 16

private class Drawing(private val context: Context) {
    private val folder = File(context.filesDir, "widget")
    private val content = JSONObject(File(folder, "widget.json").readText())
    private val light = content.getJSONObject("colors").getJSONObject("light")
    private val dark = content.getJSONObject("colors").getJSONObject("dark")
    private val files = content.getJSONArray("pictures")
    // The same picture in several sizes counts only once towards what Android allows.
    private val drawn = HashMap<String, Bitmap?>()

    // Larger text needs more room, so it gets the design of a smaller place.
    private val scale = maxOf(1f, context.resources.configuration.fontScale)

    fun views(place: SizeF): RemoteViews {
        // Those that fit come first, and among them the one closest to the size of the place.
        val designs = content.getJSONArray("designs").objects()
            .map { SizeF(it.getInt("width") * scale, it.getInt("height") * scale) to it }
            .sortedWith(
                compareBy({ (size, _) -> size.width > place.width || size.height > place.height }, { (size, _) ->
                    val (wide, high) = Pair(place.width - size.width, place.height - size.height)
                    wide * wide + high * high
                }),
            )
        // From Android 12 on the home screen itself chooses among up to 16, also while someone resizes.
        // The smallest one has to be there, because it fits everywhere.
        if (Build.VERSION.SDK_INT >= 31) {
            val some = designs.take(MOST - 1) + designs.minBy { (size, _) -> size.width * size.height }
            return RemoteViews(some.associate { (size, design) -> size to frame(design) })
        }
        return frame(designs.first().second)
    }

    private fun frame(design: JSONObject): RemoteViews {
        val views = RemoteViews(
            context.packageName,
            when (design.getString("frame")) {
                "bare" -> R.layout.widget_bare
                "slim" -> R.layout.widget_slim
                else -> R.layout.widget_card
            },
        )
        // Android can apply this to a widget that is already there.
        views.removeAllViews(R.id.widget_parts)
        color(views, R.id.widget_surface, "setColorFilter", "surface")
        color(views, R.id.widget_rim, "setColorFilter", "rim")
        fill(views, design)
        opensApp(context, views)
        return views
    }

    private fun fill(views: RemoteViews, holder: JSONObject) {
        for (part in holder.optJSONArray("parts")?.objects().orEmpty()) {
            views.addView(R.id.widget_parts, part(part))
        }
    }

    private fun part(part: JSONObject): RemoteViews {
        val kind = part.getString("kind")
        val views = RemoteViews(
            context.packageName,
            when (kind) {
                "cover" -> R.layout.widget_cover
                "stacked" -> R.layout.widget_stacked
                "line" -> R.layout.widget_line
                "line_wide" -> R.layout.widget_line_wide
                "shelf" -> R.layout.widget_shelf
                "poster" -> R.layout.widget_poster
                "mosaic" -> R.layout.widget_mosaic
                "heading" -> R.layout.widget_heading
                "subheading" -> R.layout.widget_subheading
                "hero" -> R.layout.widget_hero
                "row" -> R.layout.widget_row
                "row_text" -> R.layout.widget_row_text
                "recent" -> R.layout.widget_recent
                "artists" -> R.layout.widget_artists
                "artist" -> R.layout.widget_artist
                "artist_row" -> R.layout.widget_artist_row
                "columns" -> R.layout.widget_columns
                "column" -> R.layout.widget_column
                else -> throw IllegalArgumentException(kind)
            },
        )
        views.removeAllViews(R.id.widget_parts)
        text(views, part, "title", R.id.widget_title, "text")
        text(views, part, "detail", R.id.widget_detail, "quiet")
        text(views, part, "label", R.id.widget_label, if (kind == "recent") "quiet" else "accent")
        text(views, part, "rank", R.id.widget_rank, if (kind == "hero") "bright" else "accent")
        color(views, R.id.widget_logo, "setColorFilter", "accent")
        if (kind == "heading") {
            views.setViewVisibility(R.id.widget_logo, if (part.has("detail")) View.VISIBLE else View.GONE)
        }
        if (kind == "line") views.setInt(R.id.widget_title, "setMaxLines", if (scale > 1.1f) 1 else 2)
        color(views, R.id.widget_tint, "setColorFilter", "tint")
        picture(kind, part)?.let { views.setImageViewBitmap(R.id.widget_picture, it) }
        // Only a picture without a visible title says what it shows.
        if (kind in listOf("cover", "stacked", "shelf")) {
            views.setContentDescription(R.id.widget_picture, part.optString("title"))
        }
        fill(views, part)
        return views
    }

    private fun text(views: RemoteViews, part: JSONObject, name: String, id: Int, role: String) {
        if (!part.has(name)) return views.setViewVisibility(id, View.GONE)
        views.setViewVisibility(id, View.VISIBLE)
        views.setTextViewText(id, part.getString(name))
        color(views, id, "setTextColor", role)
    }

    private fun color(views: RemoteViews, id: Int, method: String, role: String) {
        val (day, night) = listOf(light, dark).map { Color.parseColor(it.getString(role)) }
        if (Build.VERSION.SDK_INT >= 31) return views.setColorInt(id, method, day, night)
        val mode = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        views.setInt(id, method, if (mode == Configuration.UI_MODE_NIGHT_YES) night else day)
    }

    private fun picture(kind: String, part: JSONObject): Bitmap? {
        val places = part.optJSONArray("pictures") ?: return null
        val names = (0 until places.length()).map { files.getString(places.getInt(it)) }
        return when (kind) {
            "mosaic" -> drawn.getOrPut(names.toString()) { mosaic(names) }
            "poster" -> cover(names[0], 400, 0.06f)
            "cover" -> cover(names[0], 240, 0.14f)
            "artist", "artist_row" -> cover(names[0], 160, 0.5f)
            else -> cover(names[0], 160, 0.16f)
        }
    }

    // A square with round corners.
    private fun cover(name: String, size: Int, corner: Float): Bitmap? = drawn.getOrPut("$name $size $corner") {
        square(size) { put(it, name, RectF(0f, 0f, size.toFloat(), size.toFloat()), corner) }
    }

    // The first one is as large as four of the others.
    private fun mosaic(names: List<String>): Bitmap = square(480) { canvas ->
        val cells = listOf(RectF(0f, 0f, 316f, 316f)) + listOf(0 to 2, 1 to 2, 2 to 0, 2 to 1, 2 to 2).map { (row, column) ->
            RectF(column * 164f, row * 164f, column * 164f + 152f, row * 164f + 152f)
        }
        for ((name, cell) in names.zip(cells)) put(canvas, name, cell, if (cell.width() > 200) 0.06f else 0.1f)
    }

    private fun square(size: Int, draw: (Canvas) -> Unit): Bitmap =
        Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888).also { draw(Canvas(it)) }

    private fun put(canvas: Canvas, name: String, place: RectF, corner: Float) {
        // A damaged file leaves its place empty.
        val picture = BitmapFactory.decodeFile(File(folder, name).path) ?: return
        val scale = maxOf(place.width() / picture.width, place.height() / picture.height)
        val middle = Matrix().apply {
            setScale(scale, scale)
            postTranslate(
                place.centerX() - picture.width * scale / 2,
                place.centerY() - picture.height * scale / 2,
            )
        }
        val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
        paint.shader = BitmapShader(picture, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply { setLocalMatrix(middle) }
        val radius = place.width() * corner
        canvas.drawRoundRect(place, radius, radius, paint)
    }
}

private fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
