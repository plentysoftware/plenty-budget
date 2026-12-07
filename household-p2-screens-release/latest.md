# household-p2-screens-release: cancelled

- commit: eab762928e26cbc47bd746904cfe172d22ed5f44
- ref: p2-screens
- run: https://github.com/plentysoftware/plenty-budget/actions/runs/47804139365
- time: 2026-12-07T10:51:58Z

## Errors
```
```
## End of the log
```
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.

> Configure project :app
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Configure project :plenty-apps:commons
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Task :plenty-apps:commons:preBuild UP-TO-DATE
> Task :app:preBuild UP-TO-DATE
> Task :plenty-apps:commons:preReleaseBuild UP-TO-DATE
> Task :app:preFossReleaseBuild UP-TO-DATE
> Task :plenty-apps:commons:mergeReleaseJniLibFolders
> Task :app:mergeFossReleaseJniLibFolders
> Task :plenty-apps:commons:mergeReleaseNativeLibs NO-SOURCE
> Task :plenty-apps:commons:copyReleaseJniLibsProjectOnly
> Task :plenty-apps:commons:dataBindingMergeDependencyArtifactsRelease
> Task :plenty-apps:commons:generateReleaseResources
> Task :app:checkFossReleaseDuplicateClasses
> Task :app:dataBindingMergeDependencyArtifactsFossRelease
> Task :app:generateFossReleaseResources
> Task :app:packageFossReleaseResources
> Task :app:generateFossReleaseBuildConfig
> Task :app:javaPreCompileFossRelease
> Task :app:mapFossReleaseSourceSetPaths
> Task :app:createFossReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksFossRelease
> Task :app:extractProguardFiles
> Task :app:mergeFossReleaseStartupProfile

> Task :app:fetchTessdata
tessdata eng.traineddata sha256=7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2 size=4113088

> Task :app:generateFossReleaseAssets UP-TO-DATE
> Task :app:extractFossReleaseVersionControlInfo
> Task :app:writeFossReleaseAppMetadata
> Task :app:writeFossReleaseSigningConfigVersions
> Task :plenty-apps:commons:packageReleaseResources
> Task :plenty-apps:commons:processReleaseNavigationResources
> Task :app:mergeFossReleaseNativeLibs
> Task :plenty-apps:commons:prepareReleaseArtProfile
> Task :plenty-apps:commons:javaPreCompileRelease
> Task :plenty-apps:commons:writeReleaseAarMetadata
> Task :plenty-apps:commons:extractDeepLinksRelease
> Task :plenty-apps:commons:mapReleaseSourceSetPaths
> Task :plenty-apps:commons:generateReleaseAssets UP-TO-DATE
> Task :plenty-apps:commons:mergeReleaseAssets
> Task :plenty-apps:commons:parseReleaseLocalResources

> Task :plenty-apps:commons:processReleaseManifest
/home/runner/work/plenty-budget/plenty-budget/plenty-apps/commons/src/main/AndroidManifest.xml:63:5-65:31 Warning:
	uses-permission#${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION was tagged at AndroidManifest.xml:63 to remove other declarations but no other declaration present
/home/runner/work/plenty-budget/plenty-budget/plenty-apps/commons/src/main/AndroidManifest.xml:68:5-70:31 Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:68 to remove other declarations but no other declaration present
/home/runner/work/plenty-budget/plenty-budget/plenty-apps/commons/src/main/AndroidManifest.xml:111:9-114:57 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:111 to replace other declarations but no other declaration present

> Task :plenty-apps:commons:compileReleaseLibraryResources
> Task :plenty-apps:commons:dataBindingGenBaseClassesRelease
> Task :plenty-apps:commons:generateReleaseRFile
> Task :app:processFossReleaseNavigationResources
```
