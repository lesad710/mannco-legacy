package com.mannco.legacy

import android.text.TextUtils
import android.view.View
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.recyclerview.widget.RecyclerView
import coil.load
import org.json.JSONObject

class ItemCardAdapter(
    initial: List<JSONObject>,
    private val shop: Boolean,
    private val onClick: (JSONObject) -> Unit,
    private val onBuy: ((JSONObject) -> Unit)? = null
) : RecyclerView.Adapter<ItemCardAdapter.VH>() {
    private var items: List<JSONObject> = initial

    fun submit(list: List<JSONObject>) {
        items = list
        notifyDataSetChanged()
    }

    class VH(
        val root: LinearLayout,
        val icon: ImageView,
        val name: TextView,
        val meta: TextView,
        val price: TextView,
        val action: TextView
    ) : RecyclerView.ViewHolder(root)

    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): VH {
        val ctx = App.ctx
        val root = LinearLayout(ctx)
        root.orientation = LinearLayout.VERTICAL
        root.setBackground(roundedBg(C.card, 12f, C.line, 1.2f))
        root.setPadding(d(10), d(10), d(10), d(10))
        val lp = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        lp.setMargins(d(4), d(4), d(4), d(4))
        root.layoutParams = lp

        val icon = ImageView(ctx)
        icon.scaleType = ImageView.ScaleType.FIT_CENTER
        val ilp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, d(70))
        root.addView(icon, ilp)

        val name = ctx.tv("", 11.5f, C.text, bold = true)
        name.maxLines = 2
        name.minLines = 2
        name.ellipsize = TextUtils.TruncateAt.END
        name.setPadding(0, d(6), 0, 0)
        root.addView(name, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        val meta = ctx.tv("", 10f, C.dim)
        meta.maxLines = 1
        meta.ellipsize = TextUtils.TruncateAt.END
        meta.setPadding(0, d(3), 0, 0)
        root.addView(meta, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        val bottom = hrow()
        val price = ctx.tv("", 11.5f, C.coin, bold = true)
        bottom.addView(price, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val action = ctx.btn("Купить", 0) { }
        action.textSize = 11f
        action.setPadding(d(10), d(6), d(10), d(6))
        bottom.addView(action, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val blp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        blp.topMargin = d(8)
        root.addView(bottom, blp)

        return VH(root, icon, name, meta, price, action)
    }

    override fun onBindViewHolder(holder: VH, position: Int) {
        val item = items[position]
        val url = Api.imageUrl(item)
        if (url.isNotEmpty()) holder.icon.load(url) { crossfade(true) } else holder.icon.setImageDrawable(null)
        holder.name.text = item.s("name")
        holder.meta.text = "${kindRu(item.s("kind"))} · ${rarityRu(item.s("rarity"))}"
        holder.meta.setTextColor(rarityColor(item.s("rarity")))
        holder.price.text = "${item.i("price_tokens")} ж."
        if (shop) {
            holder.action.visibility = View.VISIBLE
            holder.action.setOnClickListener { onBuy?.invoke(item) }
        } else {
            holder.action.visibility = View.GONE
        }
        val used = if (item.b("listed")) "на маркете" else if (item.b("in_trade")) "в обмене" else if (item.b("locked")) "заблокирован" else ""
        if (used.isNotEmpty()) holder.price.text = used
        holder.root.setOnClickListener { onClick(item) }
    }

    override fun getItemCount(): Int = items.size
}
