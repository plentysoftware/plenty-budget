# household-p2-screens-release: failure

- commit: c92083aec0df449a93b32a34d785330a62548bbc
- ref: p2-screens
- run: https://github.com/plentysoftware/plenty-budget/actions/runs/47803583829
- time: 2026-12-07T10:48:20Z

## Errors
```
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:93:24: Unresolved reference 'net'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:38: Cannot infer type for type parameter 'T'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:38: Cannot infer type for type parameter 'R'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:42: Cannot infer type for type parameter 'T'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:95:24: Unresolved reference 'security'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:95:117: Unresolved reference 'it'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:96:68: Unresolved reference 'size'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:97:19: Unresolved reference 'size'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:97:108: Unresolved reference 'size'.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1796640488316.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts' line: 86

* What went wrong:
Script compilation errors:

  Line 86: val fetchTessdata by tasks.registering {
                                      ^ 'fun RegisteringDomainObjectDelegateProviderWithAction<out TaskContainer, Task>.provideDelegate(receiver: Any?, property: KProperty<*>): ExistingDomainObjectDelegate<TaskProvider<Task>>' is deprecated. Use 'val task = tasks.register(name) { }' instead. See the Gradle 9.6 upgrading guide.
--
                                  ^ Unresolved reference 'net'.

  Line 94:         val bytes = url.openStream().use { it.readBytes() }
                                                ^ Cannot infer type for type parameter 'T'. Specify it explicitly.

--
                                  ^ Unresolved reference 'security'.

  Line 95:         val sha = java.security.MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
                                                                                                                               ^ Unresolved reference 'it'.

  Line 96:         println("tessdata eng.traineddata sha256=$sha size=${bytes.size}")
                                                                              ^ Unresolved reference 'size'.

  Line 97:         if (bytes.size < 1_000_000) throw GradleException("The language file download looks wrong (${bytes.size} bytes)")
                             ^ Unresolved reference 'size'.

  Line 97:         if (bytes.size < 1_000_000) throw GradleException("The language file download looks wrong (${bytes.size} bytes)")
                                                                                                                      ^ Unresolved reference 'size'.

12 errors

* Try:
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
w: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:86:28: 'fun RegisteringDomainObjectDelegateProviderWithAction<out TaskContainer, Task>.provideDelegate(receiver: Any?, property: KProperty<*>): ExistingDomainObjectDelegate<TaskProvider<Task>>' is deprecated. Use 'val task = tasks.register(name) { }' instead. See the Gradle 9.6 upgrading guide.
w: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:86:28: 'fun <T : Any, C : NamedDomainObjectContainer<T>> C.registering(action: T.() -> Unit): RegisteringDomainObjectDelegateProviderWithAction<out C, T>' is deprecated. Use 'val element = register(name) { }' instead. See the Gradle 9.6 upgrading guide.
w: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:86:28: 'fun <T> ExistingDomainObjectDelegate<out T>.getValue(receiver: Any?, property: KProperty<*>): T' is deprecated. Use the named() API instead. See the Gradle 9.6 upgrading guide.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:93:24: Unresolved reference 'net'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:38: Cannot infer type for type parameter 'T'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:38: Cannot infer type for type parameter 'R'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:94:42: Cannot infer type for type parameter 'T'. Specify it explicitly.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:95:24: Unresolved reference 'security'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:95:117: Unresolved reference 'it'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:96:68: Unresolved reference 'size'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:97:19: Unresolved reference 'size'.
e: file:///home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts:97:108: Unresolved reference 'size'.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1796640488316.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-budget/plenty-budget/app/build.gradle.kts' line: 86

* What went wrong:
Script compilation errors:

  Line 86: val fetchTessdata by tasks.registering {
                                      ^ 'fun RegisteringDomainObjectDelegateProviderWithAction<out TaskContainer, Task>.provideDelegate(receiver: Any?, property: KProperty<*>): ExistingDomainObjectDelegate<TaskProvider<Task>>' is deprecated. Use 'val task = tasks.register(name) { }' instead. See the Gradle 9.6 upgrading guide.

  Line 86: val fetchTessdata by tasks.registering {
                                      ^ 'fun <T : Any, C : NamedDomainObjectContainer<T>> C.registering(action: T.() -> Unit): RegisteringDomainObjectDelegateProviderWithAction<out C, T>' is deprecated. Use 'val element = register(name) { }' instead. See the Gradle 9.6 upgrading guide.

  Line 86: val fetchTessdata by tasks.registering {
                                      ^ 'fun <T> ExistingDomainObjectDelegate<out T>.getValue(receiver: Any?, property: KProperty<*>): T' is deprecated. Use the named() API instead. See the Gradle 9.6 upgrading guide.

  Line 93:         val url = java.net.URI("https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/eng.traineddata").toURL()
                                  ^ Unresolved reference 'net'.

  Line 94:         val bytes = url.openStream().use { it.readBytes() }
                                                ^ Cannot infer type for type parameter 'T'. Specify it explicitly.

  Line 94:         val bytes = url.openStream().use { it.readBytes() }
                                                ^ Cannot infer type for type parameter 'R'. Specify it explicitly.

  Line 94:         val bytes = url.openStream().use { it.readBytes() }
                                                    ^ Cannot infer type for type parameter 'T'. Specify it explicitly.

  Line 95:         val sha = java.security.MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
                                  ^ Unresolved reference 'security'.

  Line 95:         val sha = java.security.MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
                                                                                                                               ^ Unresolved reference 'it'.

  Line 96:         println("tessdata eng.traineddata sha256=$sha size=${bytes.size}")
                                                                              ^ Unresolved reference 'size'.

  Line 97:         if (bytes.size < 1_000_000) throw GradleException("The language file download looks wrong (${bytes.size} bytes)")
                             ^ Unresolved reference 'size'.

  Line 97:         if (bytes.size < 1_000_000) throw GradleException("The language file download looks wrong (${bytes.size} bytes)")
                                                                                                                      ^ Unresolved reference 'size'.

12 errors

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 11s
```
