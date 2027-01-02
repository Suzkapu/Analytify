package dev.dioxus.main

import android.app.Activity
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ActivityNotFoundException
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
import android.net.Uri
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
// how that changes with the size is decided in Rust, in crates/widget. The app leaves the
// result in a folder, and this class only draws it.
class Widget : AppWidgetProvider() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            // The app sends no action when there is something new.
            null -> redraw(context)
            TURN -> {
                val (id, view) = listOf(intent.data?.host, intent.data?.lastPathSegment)
                chosen(context).edit().putString(id, view).commit()
                redraw(context)
            }
            else -> super.onReceive(context, intent)
        }
    }

    override fun onUpdate(context: Context, widgets: AppWidgetManager, ids: IntArray) = redraw(context)

    override fun onAppWidgetOptionsChanged(context: Context, widgets: AppWidgetManager, id: Int, size: Bundle) =
        redraw(context)

    override fun onDeleted(context: Context, ids: IntArray) {
        val edit = chosen(context).edit()
        for (id in ids) edit.remove(id.toString())
        edit.apply()
    }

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
                drawing?.views(id, size(context, widgets, id))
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

// Opens a song, an artist or the app. The rows of a list may not do that on their own, Android wants
// one class of ours for all of them.
class WidgetLink : Activity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val link = intent.data
        val page = Intent(Intent.ACTION_VIEW, link).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        try {
            startActivity(if (link?.scheme == "https" && link.host == "open.spotify.com") page else app(this))
        } catch (_: ActivityNotFoundException) {
            // A phone without Spotify and without a browser.
            startActivity(app(this))
        }
        finish()
    }
}

// What someone chose by touching a widget, by its number.
private fun chosen(context: Context) = context.getSharedPreferences("widget", Context.MODE_PRIVATE)

private fun app(context: Context) = Intent(context, MainActivity::class.java)
    .setAction(Intent.ACTION_MAIN)
    .addCategory(Intent.CATEGORY_LAUNCHER)
    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

private fun opensApp(context: Context, views: RemoteViews) {
    val open = PendingIntent.getActivity(context, 0, app(context), PendingIntent.FLAG_IMMUTABLE)
    views.setOnClickPendingIntent(android.R.id.background, open)
}

private const val TURN = "turn"

// Clear areas over the headings.
private val TOUCHES = listOf(R.id.widget_touch_turn, R.id.widget_touch_span, R.id.widget_touch_right)

// The height of a row, as in its layout.
private const val ROW = 42

// The pixels of a picture in a row. Android refuses a widget whose pictures need more than one and a
// half screens, and there are many of these.
private const val SMALL = 128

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

    private lateinit var views: List<JSONObject>
    private var id = 0

    fun views(id: Int, place: SizeF): RemoteViews {
        this.id = id
        // A view can be gone, for example because its list was switched off in the settings.
        views = content.getJSONArray("views").objects()
        val name = chosen(context).getString("$id", null)?.removePrefix(start())
        val designs = (views.find { it.getString("name") == name } ?: views.first()).getJSONArray("designs").objects()
            .associateBy { SizeF(it.getInt("width") * scale, it.getInt("height") * scale) }
        // From Android 12 on the home screen itself chooses among all of them, up to 16. What it reports
        // as the size can be far from the real one, so nothing is left out here.
        if (Build.VERSION.SDK_INT >= 31) return RemoteViews(designs.mapValues { (_, design) -> frame(design, 0) })
        val (size, design) = designs.entries
            .filter { (size, _) -> size.width <= place.width && size.height <= place.height }
            .minByOrNull { (size, _) ->
                val (wide, high) = Pair(place.width - size.width, place.height - size.height)
                wide * wide + high * high
            } ?: designs.entries.first()
        return frame(design, ((place.height - size.height) / (ROW * scale)).toInt())
    }

    // Another choice in the settings counts more than an earlier touch.
    private fun start() = views.first().getString("name") + " "

    // `more` rows fit than in the smallest place for this design.
    private fun frame(design: JSONObject, more: Int): RemoteViews {
        val parts = design.getJSONArray("parts").objects()
        val columns = parts.find { it.getString("kind") == "columns" }?.let(::parts)?.map(::parts)
        val slim = design.getString("frame") == "slim"
        val views = RemoteViews(
            context.packageName,
            when {
                columns != null && columns[0].any(::isList) -> R.layout.widget_card_columns
                columns != null -> R.layout.widget_card_split
                parts.any(::isList) && slim -> R.layout.widget_slim_list
                parts.any(::isList) -> R.layout.widget_card_list
                slim -> R.layout.widget_slim
                else -> R.layout.widget_card
            },
        )
        color(views, R.id.widget_surface, "setColorFilter", "surface")
        color(views, R.id.widget_rim, "setColorFilter", "rim")
        opensApp(context, views)
        // Android can draw this over another view, whose areas must not stay.
        for (id in TOUCHES) views.setViewVisibility(id, View.GONE)
        // The words are small, so clear areas over them take the touches. They reach to the edges.
        val headings = (columns.orEmpty().flatten() + parts).filter { it.getString("kind") == "heading" }
        headings.getOrNull(0)?.let {
            turns(views, it, "turn", R.id.widget_touch_turn)
            turns(views, it, "span", R.id.widget_touch_span)
        }
        headings.getOrNull(1)?.let { turns(views, it, "turn", R.id.widget_touch_right) }
        if (columns == null) {
            fill(views, parts, more, R.id.widget_parts, R.id.widget_list, R.id.widget_still)
            return views
        }
        val heading = parts.filter { it.getString("kind") != "columns" }
        if (heading.isNotEmpty()) add(views, R.id.widget_parts, heading)
        fill(views, columns[0], more, R.id.widget_left, R.id.widget_list_left, R.id.widget_still_left)
        fill(views, columns[1], more, R.id.widget_right, R.id.widget_list, R.id.widget_still)
        return views
    }

    private fun parts(holder: JSONObject) = holder.optJSONArray("parts")?.objects().orEmpty()

    private fun isList(part: JSONObject) = part.getString("kind") == "list"

    private fun add(views: RemoteViews, id: Int, parts: List<JSONObject>) {
        // Android can apply this to a widget that is already there.
        views.removeAllViews(id)
        for (part in parts) views.addView(id, part(part))
    }

    // What stands over a list, the list itself and what stands below it. The list has its place in the
    // layout of the frame: inside an added part it stays empty on home screens that draw in the
    // background.
    private fun fill(views: RemoteViews, parts: List<JSONObject>, more: Int, over: Int, list: Int, still: Int) {
        val at = parts.indexOfFirst(::isList)
        if (at < 0) return add(views, over, parts)
        if (at > 0) add(views, over, parts.take(at))
        if (at < parts.size - 1) add(views, R.id.widget_below, parts.drop(at + 1))
        val rows = parts(parts[at])
        // Older systems can't scroll one without a service that runs all the time. They get what fits.
        if (Build.VERSION.SDK_INT < 31) {
            views.setViewVisibility(list, View.GONE)
            views.setViewVisibility(still, View.VISIBLE)
            return add(views, still, rows.take(parts[at].getInt("fits") + more))
        }
        val items = RemoteViews.RemoteCollectionItems.Builder().setViewTypeCount(1)
        rows.forEachIndexed { place, row -> items.addItem(place.toLong(), part(row, listed = true)) }
        views.setRemoteAdapter(list, items.build())
        // Each row adds its own address, and only to this class of ours.
        val link = Intent(context, WidgetLink::class.java)
        val open = PendingIntent.getActivity(context, 1, link, PendingIntent.FLAG_MUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        views.setPendingIntentTemplate(list, open)
    }

    private fun part(part: JSONObject, listed: Boolean = false): RemoteViews {
        val kind = part.getString("kind")
        val views = RemoteViews(
            context.packageName,
            when (kind) {
                "cover" -> R.layout.widget_cover
                "stacked" -> R.layout.widget_stacked
                "caption" -> R.layout.widget_caption
                "line" -> R.layout.widget_line
                "line_wide" -> R.layout.widget_line_wide
                "shelf" -> R.layout.widget_shelf
                "poster" -> R.layout.widget_poster
                "poster_top" -> R.layout.widget_poster_top
                "mosaic" -> R.layout.widget_mosaic
                "heading" -> R.layout.widget_heading
                "subheading" -> R.layout.widget_subheading
                "hero" -> R.layout.widget_hero
                "row" -> R.layout.widget_row
                "row_text" -> R.layout.widget_row_text
                "tiles" -> R.layout.widget_tiles
                "tile" -> R.layout.widget_tile
                "day" -> R.layout.widget_day
                else -> throw IllegalArgumentException(kind)
            },
        )
        text(views, part, "title", R.id.widget_title, "text")
        text(views, part, "detail", R.id.widget_detail, "quiet")
        text(views, part, "label", R.id.widget_label, if (kind in listOf("line", "line_wide")) "accent" else "quiet")
        text(views, part, "rank", R.id.widget_rank, if (kind == "hero") "bright" else "accent")
        color(views, R.id.widget_logo, "setColorFilter", "accent")
        if (kind == "heading") {
            views.setViewVisibility(R.id.widget_logo, if (part.optBoolean("logo")) View.VISIBLE else View.GONE)
        }
        for ((way, name, id) in listOf(
            Triple("turn", "title", R.id.widget_title),
            Triple("span", "detail", R.id.widget_detail),
        )) {
            if (part.has(way)) views.setTextViewText(id, "${part.getString(name)} ›")
        }
        if (kind == "subheading") turns(views, part, "turn", R.id.widget_title)
        opens(views, part, kind, listed)
        color(views, R.id.widget_tint, "setColorFilter", "tint")
        val chart = part.optJSONObject("chart")
        (chart?.let(::chart) ?: picture(kind, part))?.let { views.setImageViewBitmap(R.id.widget_picture, it) }
        // A list reuses its rows, so a cover has to take the colour of a graphic away again.
        if (chart != null) {
            color(views, R.id.widget_picture, "setColorFilter", if (kind == "hero") "bright" else "accent")
        } else {
            views.setInt(R.id.widget_picture, "setColorFilter", Color.TRANSPARENT)
        }
        // Only a picture without a visible title says what it shows.
        if (kind in listOf("cover", "stacked", "shelf")) {
            views.setContentDescription(R.id.widget_picture, part.optString("title"))
        }
        if (part.has("parts")) add(views, R.id.widget_parts, parts(part))
        return views
    }

    // A touch on a heading shows the next list or period, without the app.
    private fun turns(views: RemoteViews, part: JSONObject, way: String, id: Int) {
        if (!part.has(way)) return
        val (text, hint) = when (way) {
            "turn" -> Pair(part.getString("title"), R.string.widget_turn)
            else -> Pair(part.getString("detail"), R.string.widget_span)
        }
        views.setViewVisibility(id, View.VISIBLE)
        views.setContentDescription(id, "$text, ${context.getString(hint)}")
        val to = Uri.Builder().scheme("widget").authority("${this.id}").appendPath(start() + part.getString(way)).build()
        val turn = Intent(context, Widget::class.java).setAction(TURN).setData(to)
        views.setOnClickPendingIntent(id, PendingIntent.getBroadcast(context, 0, turn, PendingIntent.FLAG_IMMUTABLE))
    }

    private fun opens(views: RemoteViews, part: JSONObject, kind: String, listed: Boolean) {
        val link = if (part.has("link")) Uri.parse(part.getString("link")) else null
        if (listed) {
            val id = if (kind == "stacked") R.id.widget_picture else R.id.widget_open
            return views.setOnClickFillInIntent(id, Intent().setData(link))
        }
        if (link == null) return
        val open = Intent(context, WidgetLink::class.java).setData(link)
        views.setOnClickPendingIntent(R.id.widget_open, PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE))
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
            "poster", "poster_top" -> cover(names[0], 400, if (part.optBoolean("round")) 0.5f else 0.06f)
            "cover" -> cover(names[0], 240, if (part.optBoolean("round")) 0.5f else 0.14f)
            else -> cover(names[0], SMALL, if (part.optBoolean("round")) 0.5f else 0.16f)
        }
    }

    // White, because the colour follows light and dark on its own.
    private fun chart(chart: JSONObject): Bitmap = drawn.getOrPut(chart.toString()) {
        val size = if (chart.has("donut")) 240 else SMALL
        square(size) { canvas ->
            canvas.scale(size / 240f, size / 240f)
            val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.WHITE }
            if (chart.has("bar")) {
                // Even an empty day leaves a line to stand on.
                val high = maxOf(10f, 240f * chart.getDouble("bar").toFloat())
                canvas.drawRoundRect(RectF(60f, 240f - high, 180f, 240f), 24f, 24f, paint)
                return@square
            }
            val parts = chart.optJSONArray("donut")?.let { all -> (0 until all.length()).map { all.getDouble(it) } }
                ?: listOf(chart.getDouble("ring"))
            val ring = RectF(24f, 24f, 216f, 216f)
            paint.style = Paint.Style.STROKE
            paint.strokeWidth = 44f
            paint.alpha = 45
            canvas.drawArc(ring, 0f, 360f, false, paint)
            var from = -90f
            parts.forEachIndexed { at, part ->
                val wide = 360f * part.toFloat()
                paint.alpha = listOf(255, 190, 140, 105, 80)[minOf(at, 4)]
                // A small gap between two parts.
                canvas.drawArc(ring, from, maxOf(1f, wide - if (parts.size > 1) 3f else 0f), false, paint)
                from += wide
            }
        }
    }!!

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
