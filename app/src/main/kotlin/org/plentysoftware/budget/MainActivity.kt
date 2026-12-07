package org.plentysoftware.budget

import org.fossify.commons.activities.BaseSimpleActivity

class MainActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}
