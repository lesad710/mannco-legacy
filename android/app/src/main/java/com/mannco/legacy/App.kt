package com.mannco.legacy

import android.app.Application
import android.util.Log
import java.io.File

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        ctx = this
        Api.init(this)
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, ex ->
            try {
                val trace = Log.getStackTraceString(ex)
                File(filesDir, "last_crash.txt").writeText(trace)
            } catch (_: Throwable) {
            }
            previous?.uncaughtException(thread, ex)
        }
    }

    companion object {
        lateinit var ctx: App
    }
}
