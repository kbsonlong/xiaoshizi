import java.io.File
import org.apache.tools.ant.taskdefs.condition.Os
import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.logging.LogLevel
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.TaskAction

open class BuildTask : DefaultTask() {
    @Input
    var rootDirRel: String? = null
    @Input
    var target: String? = null
    @Input
    var abi: String? = null
    @Input
    var release: Boolean? = null

    @TaskAction
    fun assemble() {
        val executable = """npm""";
        try {
            runTauriCli(executable)
            copyRequiredSharedLibs()
        } catch (e: Exception) {
            if (Os.isFamily(Os.FAMILY_WINDOWS)) {
                // Try different Windows-specific extensions
                val fallbacks = listOf(
                    "$executable.exe",
                    "$executable.cmd",
                    "$executable.bat",
                )
                
                var lastException: Exception = e
                for (fallback in fallbacks) {
                    try {
                        runTauriCli(fallback)
                        return
                    } catch (fallbackException: Exception) {
                        lastException = fallbackException
                    }
                }
                throw lastException
            } else {
                throw e;
            }
        }
    }

    fun runTauriCli(executable: String) {
        val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
        val target = target ?: throw GradleException("target cannot be null")
        val release = release ?: throw GradleException("release cannot be null")
        val args = listOf("run", "--", "tauri", "android", "android-studio-script");

        project.exec {
            workingDir(File(project.projectDir, rootDirRel))
            executable(executable)
            args(args)
            if (project.logger.isEnabled(LogLevel.DEBUG)) {
                args("-vv")
            } else if (project.logger.isEnabled(LogLevel.INFO)) {
                args("-v")
            }
            if (release) {
                args("--release")
            }
            args(listOf("--target", target))
        }.assertNormalExitValue()
    }

    private fun copyRequiredSharedLibs() {
        val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
        val target = target ?: throw GradleException("target cannot be null")
        val abi = abi ?: throw GradleException("abi cannot be null")
        val release = release ?: throw GradleException("release cannot be null")

        val triple = when (target) {
            "aarch64" -> "aarch64-linux-android"
            "armv7" -> "armv7-linux-androideabi"
            "i686" -> "i686-linux-android"
            "x86_64" -> "x86_64-linux-android"
            else -> throw GradleException("unknown Rust target: $target")
        }

        val profileDir = if (release) "release" else "debug"
        val rootDir = File(project.projectDir, rootDirRel)
        val outDir = File(rootDir, "target/$triple/$profileDir")
        val jniLibsDir = File(project.projectDir, "src/main/jniLibs/$abi")
        if (!jniLibsDir.exists()) {
            jniLibsDir.mkdirs()
        }

        val requiredLibs = listOf(
            "libsherpa-onnx-c-api.so",
            "libonnxruntime.so",
        )
        for (lib in requiredLibs) {
            val candidates = listOf(
                File(outDir, lib),
                File(outDir, "deps/$lib"),
            )
            val source = candidates.firstOrNull { it.exists() }
            if (source == null) {
                project.logger.log(LogLevel.WARN, "missing required shared lib for $target ($abi): $lib")
                continue
            }
            project.copy {
                from(source)
                into(jniLibsDir)
            }
        }
    }
}
