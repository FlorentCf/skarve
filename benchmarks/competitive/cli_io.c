/* Linux CLI I/O replay. The waited-for child's counters accrue
   to this single-threaded parent on waitpid. Read only our own counters.
   Build with cc -std=c11 -O2 -Wall -Wextra -Werror cli_io.c -o cli_io.
   The separate file residency experiment builds with -DCLI_CLOCK, using
   cli_meter.c's fork/waitid clock plus the same control and counters. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

struct counts {
    long long input, output, reads, writes, from_disk, to_disk, cancelled;
};

#ifdef CLI_CLOCK
static long long nanos(void) {
    struct timespec now;
    if (clock_gettime(CLOCK_MONOTONIC, &now)) exit(125);
    return 1000000000LL * now.tv_sec + now.tv_nsec;
}
#endif

static int snapshot(int fd, struct counts *c) {
    char text[1024];
    ssize_t n = pread(fd, text, sizeof(text)-1, 0);
    if (n <= 0 || (size_t)n == sizeof(text)-1) return -1;
    text[n] = 0;
    int fields = sscanf(text,
        "rchar: %lld wchar: %lld syscr: %lld syscw: %lld "
        "read_bytes: %lld write_bytes: %lld cancelled_write_bytes: %lld",
        &c->input, &c->output, &c->reads, &c->writes,
        &c->from_disk, &c->to_disk, &c->cancelled);
    return fields == 7 ? (int)n : -1;
}

/* Use no exec here. The control avoids reads by the executable loader. */
static int control(void) {
    char buf[5003];
    int src = open("/dev/zero", O_RDONLY), dest = open("/dev/null", O_WRONLY);
    return src >= 0 && dest >= 0 && read(src, buf, 5003) == 5003 &&
           read(src, buf, 97) == 97 && write(dest, buf, 1771) == 1771 ? 0 : 125;
}

int main(int argc, char **argv) {
    if (argc < 2) return 125;
    struct counts before, after;
    int fd = open("/proc/self/io", O_RDONLY | O_CLOEXEC);
    int size = snapshot(fd, &before);
    if (size < 0) return 125;
#ifdef CLI_CLOCK
    long long start = nanos();
#endif
    pid_t pid = fork();
    if (pid < 0) return 125;
    if (!pid) {
        if (dup2(STDERR_FILENO, STDOUT_FILENO) < 0) _exit(125);
#ifdef CLI_CLOCK
        alarm(180);
#else
        alarm(600);
#endif
        if (!strcmp(argv[1], "--control")) _exit(control());
        execv(argv[1], argv + 1);
        _exit(127);
    }
    int status;
#ifdef CLI_CLOCK
    siginfo_t info;
    while (waitid(P_PID, pid, &info, WEXITED | WNOWAIT) < 0) {
        if (errno != EINTR) return 125;
    }
    long long wall = nanos() - start;
    struct rusage ru;
    while (wait4(pid, &status, 0, &ru) < 0) {
        if (errno != EINTR) return 125;
    }
#else
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) return 125;
    }
#endif
    if (snapshot(fd, &after) < 0) return 125;
    close(fd);
#ifdef CLI_CLOCK
    if (strcmp(argv[1], "--control")) {
        long long cpu = 1000000LL * (ru.ru_utime.tv_sec + ru.ru_stime.tv_sec)
                         + ru.ru_utime.tv_usec + ru.ru_stime.tv_usec;
        int code = WIFEXITED(status) ? WEXITSTATUS(status) : -WTERMSIG(status);
        printf("%d %lld %lld %ld %lld %lld\n", code, wall, cpu, ru.ru_maxrss,
               after.input - before.input - size, after.from_disk - before.from_disk);
        return 0;
    }
#endif
    if (!WIFEXITED(status)) return 125;
    if (WEXITSTATUS(status)) return WEXITSTATUS(status);
    /* syscr and rchar accrue immediately after the first snapshot returns. */
    printf("%lld %lld %lld %lld %lld %lld %lld\n",
           after.input - before.input - size, after.output - before.output,
           after.reads - before.reads - 1, after.writes - before.writes,
           after.from_disk - before.from_disk, after.to_disk - before.to_disk,
           after.cancelled - before.cancelled);
    return 0;
}
