/* E41 init process for a disposable guest. Only the synthetic virtio disk is mounted. */

#define _GNU_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/mount.h>
#include <unistd.h>

static const char old_head[] = "generation 1\n";
static const char new_head[] = "generation 2\n";

static void checked(int result, const char *operation)
{
    if (result < 0) {
        perror(operation);
        exit(1);
    }
}

int main(void)
{
    checked(mount("devtmpfs", "/dev", "devtmpfs", 0, NULL), "mount devtmpfs");
    checked(mount("proc", "/proc", "proc", 0, NULL), "mount proc");
    char cmdline[4096];
    FILE *cmd = fopen("/proc/cmdline", "r");
    if (cmd == NULL || fgets(cmdline, sizeof(cmdline), cmd) == NULL) {
        return 1;
    }
    checked(fclose(cmd), "close cmdline");
    char *mode = NULL;
    for (char *arg = strtok(cmdline, " \n"); arg != NULL; arg = strtok(NULL, " \n")) {
        if (strncmp(arg, "aion=", 5) == 0) {
            mode = arg + 5;
        }
    }
    if (mode == NULL) {
        return 1;
    }
    const int abort_trial = strcmp(mode, "abort") == 0;
    const int commit_trial = strcmp(mode, "commit") == 0;
    const int read_old = strcmp(mode, "read-old") == 0;
    const int read_new = strcmp(mode, "read-new") == 0;
    if (!(abort_trial || commit_trial || read_old || read_new)) {
        return 1;
    }

    checked(mount("/dev/vda", "/data", "ext4", MS_NODEV | MS_NOSUID, "data=ordered,barrier=1"),
            "mount ext4");
    int root = open("/data", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    checked(root, "open directory");
    int lock = openat(root, "lock", O_RDWR | O_NOFOLLOW | O_CLOEXEC);
    checked(lock, "open lock");
    checked(flock(lock, LOCK_EX | LOCK_NB), "lock");
    int head = openat(root, "head", O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
    checked(head, "open head");
    char data[sizeof(old_head)];
    ssize_t length = read(head, data, sizeof(data));
    if (length != (ssize_t)(sizeof(old_head) - 1) ||
        memcmp(data, read_new ? new_head : old_head, sizeof(old_head) - 1) != 0) {
        fputs("fixture head mismatch\n", stderr);
        return 1;
    }
    checked(close(head), "close head");

    if (abort_trial || commit_trial) {
        int stage = openat(root, "stage", O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
        checked(stage, "create stage");
        if (write(stage, new_head, sizeof(new_head) - 1) != (ssize_t)(sizeof(new_head) - 1)) {
            fputs("short fixture write\n", stderr);
            return 1;
        }
        checked(fsync(stage), "sync stage");
        checked(close(stage), "close stage");
        if (commit_trial) {
            checked(renameat(root, "stage", root, "head"), "publish head");
            checked(fsync(root), "sync directory");
        }
    }
    printf("AION E41 %s ready\n", mode);
    checked(fflush(stdout), "report barrier");
    for (;;) {
        pause();
    }
}
