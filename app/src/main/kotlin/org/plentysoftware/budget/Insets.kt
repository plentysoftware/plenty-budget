package org.plentysoftware.budget

import android.view.View
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/** Keeps a screen's bottom edge clear of the gesture bar, nav bar or tablet dock. */
fun View.keepClearOfBottomBar() {
    val base = paddingBottom
    ViewCompat.setOnApplyWindowInsetsListener(this) { v, insets ->
        val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
        v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, base + bars.bottom)
        insets
    }
    ViewCompat.requestApplyInsets(this)
}
