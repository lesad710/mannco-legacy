package com.mannco.legacy

import android.app.Application
import android.os.Build
import android.util.Log
import java.io.File

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        ctx = this
        Api.init(this)
        val version = try {
            packageManager.getPackageInfo(packageName, 0).versionName ?: ""
        } catch (e: Throwable) {
            ""
        }
        RemoteLog.init(this, version)
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, ex ->
            try {
                val trace = Log.getStackTraceString(ex)
                File(filesDir, "last_crash.txt").writeText(trace)
                RemoteLog.crash(trace, this)
            } catch (_: Throwable) {
            }
            previous?.uncaughtException(thread, ex)
        }
        RemoteLog.log("App", "onCreate v=$version ${Build.MANUFACTURER} ${Build.MODEL} sdk=${Build.VERSION.SDK_INT}")
    }

    companion object {
        lateinit var ctx: App
    }
}
