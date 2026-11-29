package com.heutelbeck.rustregex4j;

import static org.assertj.core.api.Assertions.assertThat;

import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import java.util.concurrent.TimeUnit;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.condition.DisabledInNativeImage;

import lombok.val;

@Timeout(60)
@DisabledInNativeImage // starts a JVM
@DisplayName("Availability of the engine")
class EngineAvailabilityTests {

    /** Only creates limits and never compiles a regex. */
    static final class Application {
        public static void main(String[] arguments) {
            new RegexLimits(1, 1, 1, 1, 1);
        }
    }

    @Test
    @DisplayName("an application that prepares regexes does not start on a platform without an engine")
    void whenPlatformHasNoEngineThenCreatingLimitsFails() throws IOException, InterruptedException {
        assertThat(exitCodeOfApplication("-Dos.arch=unknown")).isNotZero();
    }

    @Test
    @DisplayName("an application that prepares regexes starts on a platform with an engine")
    void whenPlatformHasEngineThenCreatingLimitsSucceeds() throws IOException, InterruptedException {
        assertThat(exitCodeOfApplication("-Dapplication=started")).isZero();
    }

    private static int exitCodeOfApplication(String option) throws IOException, InterruptedException {
        val java    = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        val command = List.of(java, option, "-cp", System.getProperty("java.class.path"),
                Application.class.getName());
        val process = new ProcessBuilder(command).redirectErrorStream(true)
                .redirectOutput(ProcessBuilder.Redirect.DISCARD).start();
        assertThat(process.waitFor(30, TimeUnit.SECONDS)).isTrue();
        return process.exitValue();
    }
}
