/* Linux native command timing. Build with cc -O2 -Wall -Wextra -o meter cli_meter.c.
   The small fork parent keeps the Python coordinator's memory out of ru_maxrss.
   Stop the wall clock on exit before reading the child's accounting counters. */
#define _GNU_SOURCE
#include <errno.h>
#include <inttypes.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#ifndef COMMAND_TIMEOUT_SECONDS
#define COMMAND_TIMEOUT_SECONDS 180
#endif

static int64_t nanos(void) {
    struct timespec now;
    if (clock_gettime(CLOCK_MONOTONIC, &now)) {
        perror("clock");
        exit(125);
    }
    return (int64_t) now.tv_sec * 1000000000 + now.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc < 2) return 125;
    int64_t start = nanos();
    pid_t pid = fork();
    if (pid < 0) { perror("fork"); return 125; }
    if (!pid) {
        if (dup2(STDERR_FILENO, STDOUT_FILENO) < 0) _exit(125);
        alarm(COMMAND_TIMEOUT_SECONDS);
        execv(argv[1], argv + 1);
        perror("execv");
        _exit(127);
    }
    siginfo_t info;
    while (waitid(P_PID, pid, &info, WEXITED | WNOWAIT) < 0) {
        if (errno != EINTR) return 125;
    }
    int64_t wall = nanos() - start;
    char path[80], line[160];
    snprintf(path, sizeof(path), "/proc/%ld/io", (long)pid);
    FILE *f = fopen(path, "r");
    long long logical = -1, physical = -1;
    if (f) {
        while (fgets(line, sizeof(line), f)) {
            if (sscanf(line, "rchar: %lld", &logical) == 1) continue;
            if (sscanf(line, "read_bytes: %lld", &physical) == 1) continue;
        }
        fclose(f);
    }
    struct rusage ru;
    int status;
    while (wait4(pid, &status, 0, &ru) < 0) {
        if (errno != EINTR) return 125;
    }
    int code = WIFEXITED(status) ? WEXITSTATUS(status) : -WTERMSIG(status);
    long long cpu = 1000000LL * (ru.ru_utime.tv_sec + ru.ru_stime.tv_sec)
                    + ru.ru_utime.tv_usec + ru.ru_stime.tv_usec;
    printf("%d %" PRId64 " %lld %ld %lld %lld\n",
           code, wall, cpu, ru.ru_maxrss, logical, physical);
    return 0;
}
