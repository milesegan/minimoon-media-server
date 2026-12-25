#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <net/if.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <ifaddrs.h>
#include <pthread.h>

#ifdef __APPLE__
#include <sys/mount.h>
#include <CoreFoundation/CoreFoundation.h>
#include <CoreServices/CoreServices.h>
#include <DiskArbitration/DiskArbitration.h>
#include <IOKit/pwr_mgt/IOPMLib.h>
#endif

// ---------------------------------------------------------------------------
// Terminal helpers
// ---------------------------------------------------------------------------

int32_t mmp_stdout_is_tty(void) {
    return isatty(STDOUT_FILENO) ? 1 : 0;
}

uint32_t mmp_term_width(void) {
    struct winsize ws;
    memset(&ws, 0, sizeof(ws));
    if (ioctl(STDOUT_FILENO, TIOCGWINSZ, &ws) == 0 && ws.ws_col > 0) {
        return (uint32_t)ws.ws_col;
    }
    return 80;
}

// ---------------------------------------------------------------------------
// System appearance (macOS dark mode detection)
// ---------------------------------------------------------------------------

int32_t mmp_is_dark_mode(void) {
#ifdef __APPLE__
    CFTypeRef val = CFPreferencesCopyAppValue(
        CFSTR("AppleInterfaceStyle"), kCFPreferencesCurrentApplication);
    if (!val) {
        return 0;
    }
    int32_t dark = 0;
    if (CFGetTypeID(val) == CFStringGetTypeID()) {
        if (CFStringCompare((CFStringRef)val, CFSTR("Dark"), kCFCompareCaseInsensitive) == kCFCompareEqualTo) {
            dark = 1;
        }
    }
    CFRelease(val);
    return dark;
#else
    return 1;
#endif
}

// ---------------------------------------------------------------------------
// Hostname
// ---------------------------------------------------------------------------

int64_t mmp_hostname(uint8_t *out, size_t out_len) {
    if (!out || out_len == 0) return -1;
    char buf[256];
    memset(buf, 0, sizeof(buf));
    if (gethostname(buf, sizeof(buf) - 1) != 0) {
        return -1;
    }
    size_t len = strlen(buf);
    if (len > out_len) len = out_len;
    memcpy(out, buf, len);
    return (int64_t)len;
}

// ---------------------------------------------------------------------------
// Safe open inside shared folder (O_NOFOLLOW component by component)
// ---------------------------------------------------------------------------

static int is_hidden_comp(const char *s, size_t len) {
    if (len == 0 || s[0] == '.') return 1;
    char lower[64];
    size_t n = len < sizeof(lower) - 1 ? len : sizeof(lower) - 1;
    for (size_t i = 0; i < n; i++) {
        char c = s[i];
        lower[i] = (c >= 'A' && c <= 'Z') ? (char)(c + 32) : c;
    }
    lower[n] = '\0';
    if (strcmp(lower, "desktop.ini") == 0) return 1;
    if (strcmp(lower, "thumbs.db") == 0) return 1;
    if (strcmp(lower, "$recycle.bin") == 0) return 1;
    if (strcmp(lower, "system volume information") == 0) return 1;
    if (strncmp(lower, "albumartsmall", 13) == 0) return 1;
    if (strncmp(lower, "albumart_{", 10) == 0) return 1;
    return 0;
}

int32_t mmp_open_inside(const uint8_t *root, size_t root_len,
                        const uint8_t *rel, size_t rel_len) {
    if (!root || root_len == 0 || !rel || rel_len == 0) return -ENOENT;
    if (memchr(root, '\0', root_len) != NULL || memchr(rel, '\0', rel_len) != NULL) return -EINVAL;
    char *root_c = (char *)malloc(root_len + 1);
    if (!root_c) return -ENOMEM;
    memcpy(root_c, root, root_len);
    root_c[root_len] = '\0';

    int dir_fd = open(root_c, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    free(root_c);
    if (dir_fd < 0) return -errno;

    size_t pos = 0;
    while (pos < rel_len) {
        size_t slash = pos;
        while (slash < rel_len && rel[slash] != '/') slash++;
        size_t comp_len = slash - pos;
        int is_last = (slash == rel_len);
        if (comp_len == 0 ||
            (comp_len == 1 && rel[pos] == '.') ||
            (comp_len == 2 && rel[pos] == '.' && rel[pos + 1] == '.') ||
            is_hidden_comp((const char *)(rel + pos), comp_len)) {
            close(dir_fd);
            return -ENOENT;
        }
        char *comp = (char *)malloc(comp_len + 1);
        if (!comp) {
            close(dir_fd);
            return -ENOMEM;
        }
        memcpy(comp, rel + pos, comp_len);
        comp[comp_len] = '\0';

        int flags = O_RDONLY | O_NOFOLLOW | O_CLOEXEC | (is_last ? O_NONBLOCK : O_DIRECTORY);
        int next_fd = openat(dir_fd, comp, flags);
        int saved_errno = errno;
        free(comp);
        close(dir_fd);
        if (next_fd < 0) return -saved_errno;

        if (is_last) {
            struct stat st;
            if (fstat(next_fd, &st) != 0 || !S_ISREG(st.st_mode)) {
                close(next_fd);
                return -ENOENT;
            }
            return next_fd;
        }
        dir_fd = next_fd;
        pos = slash + 1;
    }
    close(dir_fd);
    return -ENOENT;
}

int32_t mmp_write_file_atomic_0600(const uint8_t *path, size_t path_len,
                                   const uint8_t *data, size_t data_len) {
    if (!path || path_len == 0) return -EINVAL;
    if (memchr(path, '\0', path_len) != NULL) return -EINVAL;
    if (data_len > 0 && !data) return -EINVAL;

    char *path_c = (char *)malloc(path_len + 1);
    if (!path_c) return -ENOMEM;
    memcpy(path_c, path, path_len);
    path_c[path_len] = '\0';

    // Create sibling temp file with strict 0600 permissions before writing any secret bytes
    // Allow 48 bytes for ".<pid>.<seq>" (two 20-digit unsigned longs + 2 dots + NUL)
    size_t tmpl_len = path_len + 48;
    char *tmp_path = (char *)malloc(tmpl_len + 1);
    if (!tmp_path) {
        free(path_c);
        return -ENOMEM;
    }
    int fd = -1;
    // Generate unique filename and open with O_CREAT | O_EXCL | O_WRONLY | O_CLOEXEC, mode 0600
    unsigned long pid = (unsigned long)getpid();
    static unsigned long seq = 0;
    for (int attempt = 0; attempt < 64; attempt++) {
        unsigned long n = __sync_add_and_fetch(&seq, 1);
        int needed = snprintf(tmp_path, tmpl_len + 1, "%s.%lu.%lu", path_c, pid, n);
        if (needed < 0 || (size_t)needed > tmpl_len) {
            free(tmp_path);
            free(path_c);
            return -ENAMETOOLONG;
        }
        fd = open(tmp_path, O_CREAT | O_EXCL | O_WRONLY | O_CLOEXEC, (mode_t)0600);
        if (fd >= 0) break;
        if (errno != EEXIST) {
            int saved = errno;
            free(tmp_path);
            free(path_c);
            return -saved;
        }
    }
    if (fd < 0) {
        free(tmp_path);
        free(path_c);
        return -EEXIST;
    }

    size_t written = 0;
    while (written < data_len) {
        ssize_t n = write(fd, data + written, data_len - written);
        if (n < 0) {
            if (errno == EINTR) continue;
            int saved = errno;
            close(fd);
            unlink(tmp_path);
            free(tmp_path);
            free(path_c);
            return -saved;
        }
        written += (size_t)n;
    }

    if (fsync(fd) != 0) {
        int saved = errno;
        close(fd);
        unlink(tmp_path);
        free(tmp_path);
        free(path_c);
        return -saved;
    }
    if (close(fd) != 0) {
        int saved = errno;
        unlink(tmp_path);
        free(tmp_path);
        free(path_c);
        return -saved;
    }
    if (rename(tmp_path, path_c) != 0) {
        int saved = errno;
        unlink(tmp_path);
        free(tmp_path);
        free(path_c);
        return -saved;
    }
    free(tmp_path);
    free(path_c);
    return 0;
}

int32_t mmp_chmod_0600(const uint8_t *path, size_t path_len) {
    if (!path || path_len == 0) return -EINVAL;
    if (memchr(path, '\0', path_len) != NULL) return -EINVAL;
    char *path_c = (char *)malloc(path_len + 1);
    if (!path_c) return -ENOMEM;
    memcpy(path_c, path, path_len);
    path_c[path_len] = '\0';
    int rc = chmod(path_c, 0600);
    int saved = errno;
    free(path_c);
    return rc == 0 ? 0 : -saved;
}

int64_t mmp_pread_fd(int32_t fd, uint64_t offset, uint8_t *out, size_t out_len) {
    if (fd < 0 || !out) return -EBADF;
    ssize_t n;
    do {
        n = pread(fd, out, out_len, (off_t)offset);
    } while (n < 0 && errno == EINTR);
    if (n < 0) return -errno;
    return (int64_t)n;
}

int32_t mmp_fstat_fd(int32_t fd, uint64_t *out_size, int64_t *out_mtime_ns) {
    if (fd < 0) return -EBADF;
    struct stat st;
    if (fstat(fd, &st) != 0) return -errno;
    if (!S_ISREG(st.st_mode)) return -ENOENT;
    if (out_size) *out_size = (uint64_t)st.st_size;
    if (out_mtime_ns) {
#ifdef __APPLE__
        *out_mtime_ns = (int64_t)st.st_mtimespec.tv_sec * 1000000000LL + (int64_t)st.st_mtimespec.tv_nsec;
#else
        *out_mtime_ns = (int64_t)st.st_mtim.tv_sec * 1000000000LL + (int64_t)st.st_mtim.tv_nsec;
#endif
    }
    return 0;
}

void mmp_close_fd(int32_t fd) {
    if (fd >= 0) close(fd);
}

int64_t mmp_peer_ip(int32_t fd, uint8_t *out, size_t out_len) {
    if (fd < 0 || !out || out_len < 16) return 0;
    struct sockaddr_storage ss;
    socklen_t slen = sizeof(ss);
    if (getpeername(fd, (struct sockaddr *)&ss, &slen) != 0) return 0;
    char buf[INET6_ADDRSTRLEN];
    memset(buf, 0, sizeof(buf));
    if (ss.ss_family == AF_INET) {
        struct sockaddr_in *s4 = (struct sockaddr_in *)&ss;
        if (!inet_ntop(AF_INET, &s4->sin_addr, buf, sizeof(buf))) return 0;
    } else if (ss.ss_family == AF_INET6) {
        struct sockaddr_in6 *s6 = (struct sockaddr_in6 *)&ss;
        if (!inet_ntop(AF_INET6, &s6->sin6_addr, buf, sizeof(buf))) return 0;
    } else {
        return 0;
    }
    size_t len = strlen(buf);
    if (len > out_len) len = out_len;
    memcpy(out, buf, len);
    return (int64_t)len;
}

// ---------------------------------------------------------------------------
// Preferred LAN IPv4 address via getifaddrs
// ---------------------------------------------------------------------------

static int starts_with_ci(const char *s, const char *prefix) {
    while (*prefix) {
        char a = *s++;
        char b = *prefix++;
        if (a >= 'A' && a <= 'Z') a = (char)(a + 32);
        if (b >= 'A' && b <= 'Z') b = (char)(b + 32);
        if (a != b) return 0;
    }
    return 1;
}

static int is_excluded_iface(const char *name) {
    static const char *const excluded[] = {
        "lo", "utun", "tun", "tap", "ppp", "ipsec",
        "bridge", "awdl", "llw", "docker", "veth", "vmnet", NULL
    };
    for (int i = 0; excluded[i]; i++) {
        if (starts_with_ci(name, excluded[i])) return 1;
    }
    return 0;
}

static int iface_priority(const char *name) {
    if (starts_with_ci(name, "en") || starts_with_ci(name, "eth")) return 4;
    if (starts_with_ci(name, "wlan") || starts_with_ci(name, "wl") || starts_with_ci(name, "wi")) return 3;
    if (starts_with_ci(name, "bridge") || starts_with_ci(name, "br")) return 1;
    return 2;
}

static int is_private_ipv4(uint32_t ip_host) {
    uint8_t a = (uint8_t)(ip_host >> 24);
    uint8_t b = (uint8_t)(ip_host >> 16);
    if (a == 10) return 1;
    if (a == 172 && b >= 16 && b <= 31) return 1;
    if (a == 192 && b == 168) return 1;
    return 0;
}

int64_t mmp_preferred_lan_ip(uint8_t *out, size_t out_len) {
    if (!out || out_len < 16) return -1;
    struct ifaddrs *ifap = NULL;
    if (getifaddrs(&ifap) != 0) return -1;

    int found = 0;
    int best_prio = -1;
    uint32_t best_ip = 0;

    for (struct ifaddrs *ifa = ifap; ifa != NULL; ifa = ifa->ifa_next) {
        if (!ifa->ifa_addr || !ifa->ifa_name) continue;
        unsigned int flags = ifa->ifa_flags;
        if ((flags & IFF_UP) == 0 || (flags & IFF_LOOPBACK) != 0 || (flags & IFF_POINTOPOINT) != 0) {
            continue;
        }
        if (ifa->ifa_addr->sa_family != AF_INET) continue;
        if (is_excluded_iface(ifa->ifa_name)) continue;

        struct sockaddr_in *sin = (struct sockaddr_in *)ifa->ifa_addr;
        uint32_t ip = ntohl(sin->sin_addr.s_addr);
        if (!is_private_ipv4(ip)) continue;

        int prio = iface_priority(ifa->ifa_name);
        if (!found || prio > best_prio || (prio == best_prio && ip > best_ip)) {
            found = 1;
            best_prio = prio;
            best_ip = ip;
        }
    }
    freeifaddrs(ifap);

    if (!found) {
        // Fallback: routed UDP socket
        int fd = socket(AF_INET, SOCK_DGRAM, 0);
        if (fd >= 0) {
            struct sockaddr_in remote;
            memset(&remote, 0, sizeof(remote));
            remote.sin_family = AF_INET;
            remote.sin_port = htons(80);
            remote.sin_addr.s_addr = htonl(0x08080808u);
            if (connect(fd, (struct sockaddr *)&remote, sizeof(remote)) == 0) {
                struct sockaddr_in local;
                socklen_t slen = sizeof(local);
                if (getsockname(fd, (struct sockaddr *)&local, &slen) == 0) {
                    uint32_t ip = ntohl(local.sin_addr.s_addr);
                    if (is_private_ipv4(ip)) {
                        found = 1;
                        best_ip = ip;
                    }
                }
            }
            close(fd);
        }
    }

    if (!found) return 0;
    int n = snprintf((char *)out, out_len, "%u.%u.%u.%u",
                     (best_ip >> 24) & 0xFF, (best_ip >> 16) & 0xFF,
                     (best_ip >> 8) & 0xFF, best_ip & 0xFF);
    return (n > 0 && (size_t)n < out_len) ? (int64_t)n : -1;
}

// ---------------------------------------------------------------------------
// Mount point & removable drive detection
// ---------------------------------------------------------------------------

int64_t mmp_mount_point(const uint8_t *path, size_t path_len, uint8_t *out, size_t out_len) {
    if (!path || path_len == 0 || !out || out_len == 0) return -1;
    char *cpath = (char *)malloc(path_len + 1);
    if (!cpath) return -1;
    memcpy(cpath, path, path_len);
    cpath[path_len] = '\0';

#ifdef __APPLE__
    struct statfs sfs;
    memset(&sfs, 0, sizeof(sfs));
    int rc = statfs(cpath, &sfs);
    free(cpath);
    if (rc != 0) return -1;
    size_t len = strlen(sfs.f_mntonname);
    if (len > out_len) len = out_len;
    memcpy(out, sfs.f_mntonname, len);
    return (int64_t)len;
#else
    char resolved[4096];
    if (!realpath(cpath, resolved)) {
        free(cpath);
        return -1;
    }
    free(cpath);
    struct stat st;
    if (stat(resolved, &st) != 0) return -1;
    dev_t dev = st.st_dev;
    while (strcmp(resolved, "/") != 0) {
        char *slash = strrchr(resolved, '/');
        if (!slash) break;
        char parent[4096];
        if (slash == resolved) {
            strcpy(parent, "/");
        } else {
            size_t plen = (size_t)(slash - resolved);
            memcpy(parent, resolved, plen);
            parent[plen] = '\0';
        }
        struct stat pst;
        if (stat(parent, &pst) != 0 || pst.st_dev != dev) break;
        strcpy(resolved, parent);
    }
    size_t len = strlen(resolved);
    if (len > out_len) len = out_len;
    memcpy(out, resolved, len);
    return (int64_t)len;
#endif
}

#ifdef __APPLE__
static int cf_bool_prop(CFURLRef url, CFStringRef key) {
    CFTypeRef val = NULL;
    if (!CFURLCopyResourcePropertyForKey(url, key, &val, NULL) || !val) {
        return -1;
    }
    int res = -1;
    if (CFGetTypeID(val) == CFBooleanGetTypeID()) {
        res = CFBooleanGetValue((CFBooleanRef)val) ? 1 : 0;
    }
    CFRelease(val);
    return res;
}
#endif

int32_t mmp_is_removable(const uint8_t *path, size_t path_len) {
#ifdef __APPLE__
    if (!path || path_len == 0) return -1;
    CFURLRef url = CFURLCreateFromFileSystemRepresentation(
        NULL, path, (CFIndex)path_len, true);
    if (!url) return -1;
    int local = cf_bool_prop(url, kCFURLVolumeIsLocalKey);
    int internal = cf_bool_prop(url, kCFURLVolumeIsInternalKey);
    int removable = cf_bool_prop(url, kCFURLVolumeIsRemovableKey);
    int ejectable = cf_bool_prop(url, kCFURLVolumeIsEjectableKey);
    CFRelease(url);

    if (local == 0) return 0;
    if (removable == 1 || ejectable == 1 || internal == 0) return 1;
    if (local >= 0 || internal >= 0 || removable >= 0 || ejectable >= 0) return 0;
    return -1;
#else
    (void)path;
    (void)path_len;
    return -1;
#endif
}

// ---------------------------------------------------------------------------
// Sleep assertion (IOKit on macOS)
// ---------------------------------------------------------------------------

static pthread_mutex_t g_sleep_mu = PTHREAD_MUTEX_INITIALIZER;
static int g_sleep_held = 0;
#ifdef __APPLE__
static IOPMAssertionID g_sleep_id = 0;
#endif

void mmp_sleep_assertion_set(int32_t on) {
    pthread_mutex_lock(&g_sleep_mu);
#ifdef __APPLE__
    if (on && !g_sleep_held) {
        CFStringRef reason = CFSTR("MiniMoon Media Server is sharing files");
        IOReturn r = IOPMAssertionCreateWithName(
            kIOPMAssertionTypePreventUserIdleSystemSleep,
            kIOPMAssertionLevelOn,
            reason,
            &g_sleep_id);
        if (r == kIOReturnSuccess) {
            g_sleep_held = 1;
        }
    } else if (!on && g_sleep_held) {
        IOPMAssertionRelease(g_sleep_id);
        g_sleep_id = 0;
        g_sleep_held = 0;
    }
#else
    g_sleep_held = on ? 1 : 0;
#endif
    pthread_mutex_unlock(&g_sleep_mu);
}

// ---------------------------------------------------------------------------
// macOS FSEvents stream (polled from Blood, zero Blood callbacks)
// ---------------------------------------------------------------------------

#ifdef __APPLE__

typedef struct MmpFsEventNode {
    uint8_t kind;   // 1=Changed(non-write), 2=Changed(write), 3=Rescan, 4=HistoryDone
    uint64_t id;
    size_t path_len;
    char *path;
    struct MmpFsEventNode *next;
} MmpFsEventNode;

typedef struct MmpFsWatcher {
    pthread_mutex_t mu;
    pthread_cond_t ready_cv;
    int started;
    int ok;
    CFRunLoopRef run_loop;
    CFRunLoopSourceRef stop_source;
    pthread_t thread;
    char **roots;
    size_t root_count;
    uint64_t since_id;
    MmpFsEventNode *head;
    MmpFsEventNode *tail;
    size_t queued;
    uint64_t latest_id;
    int overflowed;
    size_t overflow_root_idx;
} MmpFsWatcher;

static void fse_stop_perform(void *info) {
    (void)info;
    CFRunLoopStop(CFRunLoopGetCurrent());
}

static void fse_cb(ConstFSEventStreamRef streamRef,
                   void *info,
                   size_t numEvents,
                   void *eventPaths,
                   const FSEventStreamEventFlags eventFlags[],
                   const FSEventStreamEventId eventIds[]) {
    (void)streamRef;
    MmpFsWatcher *w = (MmpFsWatcher *)info;
    char **paths = (char **)eventPaths;

    pthread_mutex_lock(&w->mu);
    for (size_t i = 0; i < numEvents; i++) {
        FSEventStreamEventFlags flag = eventFlags[i];
        FSEventStreamEventId eid = eventIds[i];
        int valid_eid = !(flag & kFSEventStreamEventFlagHistoryDone) &&
                        (eid != kFSEventStreamEventIdSinceNow);
        if (valid_eid && eid > w->latest_id) w->latest_id = eid;

        uint8_t kind = 1;
        if (flag & kFSEventStreamEventFlagHistoryDone) {
            kind = 4;
        } else if (flag & (kFSEventStreamEventFlagMustScanSubDirs |
                           kFSEventStreamEventFlagRootChanged |
                           kFSEventStreamEventFlagMount |
                           kFSEventStreamEventFlagUnmount)) {
            kind = 3;
        } else if ((flag & kFSEventStreamEventFlagItemModified) &&
                   (flag & kFSEventStreamEventFlagItemIsFile)) {
            kind = 2;
        }

        if (w->overflowed) {
            continue;
        }
        if (w->queued >= 32768) {
            // Queue cap reached: trigger synthetic Rescan of all roots on next poll
            w->overflowed = 1;
            w->overflow_root_idx = 0;
            continue;
        }
        const char *p = paths[i] ? paths[i] : "";
        size_t plen = strlen(p);
        MmpFsEventNode *node = (MmpFsEventNode *)malloc(sizeof(MmpFsEventNode));
        if (!node) {
            w->overflowed = 1;
            w->overflow_root_idx = 0;
            continue;
        }
        node->kind = kind;
        node->id = valid_eid ? eid : 0;
        node->path_len = plen;
        node->path = (char *)malloc(plen + 1);
        if (!node->path) {
            free(node);
            w->overflowed = 1;
            w->overflow_root_idx = 0;
            continue;
        }
        memcpy(node->path, p, plen + 1);
        node->next = NULL;
        if (w->tail) {
            w->tail->next = node;
            w->tail = node;
        } else {
            w->head = w->tail = node;
        }
        w->queued++;
    }
    pthread_mutex_unlock(&w->mu);
}

static void *fse_thread_main(void *arg) {
    MmpFsWatcher *w = (MmpFsWatcher *)arg;
    CFMutableArrayRef arr = CFArrayCreateMutable(NULL, (CFIndex)w->root_count, &kCFTypeArrayCallBacks);
    if (!arr) {
        pthread_mutex_lock(&w->mu);
        w->started = 1;
        w->ok = 0;
        pthread_cond_signal(&w->ready_cv);
        pthread_mutex_unlock(&w->mu);
        return NULL;
    }
    for (size_t i = 0; i < w->root_count; i++) {
        CFStringRef s = CFStringCreateWithCString(NULL, w->roots[i], kCFStringEncodingUTF8);
        if (s) {
            CFArrayAppendValue(arr, s);
            CFRelease(s);
        }
    }
    if (CFArrayGetCount(arr) == 0) {
        CFRelease(arr);
        pthread_mutex_lock(&w->mu);
        w->started = 1;
        w->ok = 0;
        pthread_cond_signal(&w->ready_cv);
        pthread_mutex_unlock(&w->mu);
        return NULL;
    }

    FSEventStreamContext ctx;
    memset(&ctx, 0, sizeof(ctx));
    ctx.info = w;

    FSEventStreamCreateFlags flags =
        kFSEventStreamCreateFlagFileEvents |
        kFSEventStreamCreateFlagNoDefer |
        kFSEventStreamCreateFlagWatchRoot;

    FSEventStreamEventId since = w->since_id == 0 ? kFSEventStreamEventIdSinceNow : w->since_id;
    FSEventStreamRef stream = FSEventStreamCreate(
        NULL, fse_cb, &ctx, arr, since, 0.25, flags);
    CFRelease(arr);

    if (!stream) {
        pthread_mutex_lock(&w->mu);
        w->started = 1;
        w->ok = 0;
        pthread_cond_signal(&w->ready_cv);
        pthread_mutex_unlock(&w->mu);
        return NULL;
    }

    CFRunLoopSourceContext sctx;
    memset(&sctx, 0, sizeof(sctx));
    sctx.perform = fse_stop_perform;
    CFRunLoopSourceRef stop_src = CFRunLoopSourceCreate(NULL, 0, &sctx);
    if (!stop_src) {
        FSEventStreamRelease(stream);
        pthread_mutex_lock(&w->mu);
        w->started = 1;
        w->ok = 0;
        pthread_cond_signal(&w->ready_cv);
        pthread_mutex_unlock(&w->mu);
        return NULL;
    }

    CFRunLoopRef rl = CFRunLoopGetCurrent();
    FSEventStreamScheduleWithRunLoop(stream, rl, kCFRunLoopDefaultMode);
    CFRunLoopAddSource(rl, stop_src, kCFRunLoopDefaultMode);
    if (!FSEventStreamStart(stream)) {
        CFRunLoopSourceInvalidate(stop_src);
        CFRelease(stop_src);
        FSEventStreamInvalidate(stream);
        FSEventStreamRelease(stream);
        pthread_mutex_lock(&w->mu);
        w->started = 1;
        w->ok = 0;
        pthread_cond_signal(&w->ready_cv);
        pthread_mutex_unlock(&w->mu);
        return NULL;
    }

    pthread_mutex_lock(&w->mu);
    w->run_loop = rl;
    w->stop_source = stop_src;
    CFRetain(rl);
    CFRetain(stop_src);
    w->started = 1;
    w->ok = 1;
    pthread_cond_signal(&w->ready_cv);
    pthread_mutex_unlock(&w->mu);

    CFRunLoopRun();

    CFRunLoopSourceInvalidate(stop_src);
    CFRelease(stop_src);
    FSEventStreamStop(stream);
    FSEventStreamInvalidate(stream);
    FSEventStreamRelease(stream);
    return NULL;
}

uint64_t mmp_fsevents_current_id(void) {
    return (uint64_t)FSEventsGetCurrentEventId();
}

uint64_t mmp_fsevents_start(const uint8_t *paths_nul, size_t paths_len, uint64_t since_id) {
    if (!paths_nul || paths_len == 0) return 0;
    size_t count = 0;
    size_t pos = 0;
    while (pos < paths_len) {
        size_t end = pos;
        while (end < paths_len && paths_nul[end] != 0) end++;
        if (end > pos) count++;
        pos = end + 1;
    }
    if (count == 0) return 0;

    MmpFsWatcher *w = (MmpFsWatcher *)calloc(1, sizeof(MmpFsWatcher));
    if (!w) return 0;
    pthread_mutex_init(&w->mu, NULL);
    pthread_cond_init(&w->ready_cv, NULL);
    w->since_id = since_id;
    w->roots = (char **)calloc(count, sizeof(char *));
    if (!w->roots) {
        pthread_cond_destroy(&w->ready_cv);
        pthread_mutex_destroy(&w->mu);
        free(w);
        return 0;
    }
    size_t idx = 0;
    pos = 0;
    while (pos < paths_len && idx < count) {
        size_t end = pos;
        while (end < paths_len && paths_nul[end] != 0) end++;
        if (end > pos) {
            size_t len = end - pos;
            w->roots[idx] = (char *)malloc(len + 1);
            if (!w->roots[idx]) {
                for (size_t i = 0; i < idx; i++) free(w->roots[i]);
                free(w->roots);
                pthread_cond_destroy(&w->ready_cv);
                pthread_mutex_destroy(&w->mu);
                free(w);
                return 0;
            }
            memcpy(w->roots[idx], paths_nul + pos, len);
            w->roots[idx][len] = '\0';
            idx++;
        }
        pos = end + 1;
    }
    w->root_count = idx;

    if (pthread_create(&w->thread, NULL, fse_thread_main, w) != 0) {
        for (size_t i = 0; i < w->root_count; i++) free(w->roots[i]);
        free(w->roots);
        pthread_cond_destroy(&w->ready_cv);
        pthread_mutex_destroy(&w->mu);
        free(w);
        return 0;
    }

    pthread_mutex_lock(&w->mu);
    while (!w->started) {
        pthread_cond_wait(&w->ready_cv, &w->mu);
    }
    int ok = w->ok;
    pthread_mutex_unlock(&w->mu);

    if (!ok) {
        pthread_join(w->thread, NULL);
        for (size_t i = 0; i < w->root_count; i++) free(w->roots[i]);
        free(w->roots);
        pthread_cond_destroy(&w->ready_cv);
        pthread_mutex_destroy(&w->mu);
        free(w);
        return 0;
    }
    return (uint64_t)(uintptr_t)w;
}

// Packs up to `out_len` bytes of queued events into `out`:
// Header: [8B latest_event_id LE]
// Followed by repeated records: [1B kind][4B path_len LE][path bytes]
// Returns total bytes written (> 8 if any events were popped, 0 if empty).
int64_t mmp_fsevents_poll(uint64_t handle, uint8_t *out, size_t out_len) {
    if (handle == 0 || !out || out_len < 16) return 0;
    MmpFsWatcher *w = (MmpFsWatcher *)(uintptr_t)handle;

    pthread_mutex_lock(&w->mu);
    if (!w->head && !w->overflowed) {
        pthread_mutex_unlock(&w->mu);
        return 0;
    }
    size_t pos = 8;
    uint64_t popped_latest = 0;

    if (w->overflowed) {
        // Discard partial queued nodes; we are issuing full-root Rescan events instead.
        while (w->head) {
            MmpFsEventNode *drop = w->head;
            w->head = drop->next;
            free(drop->path);
            free(drop);
        }
        w->tail = NULL;
        w->queued = 0;

        while (w->overflow_root_idx < w->root_count) {
            const char *rp = w->roots[w->overflow_root_idx];
            size_t rlen = rp ? strlen(rp) : 0;
            size_t need = 1 + 4 + rlen;
            if (pos + need > out_len) {
                if (pos == 8) {
                    // Single root path too large for buffer; skip so we don't stall
                    w->overflow_root_idx++;
                }
                break;
            }
            out[pos++] = 3; // Rescan
            uint32_t plen = (uint32_t)rlen;
            out[pos++] = (uint8_t)(plen & 0xFF);
            out[pos++] = (uint8_t)((plen >> 8) & 0xFF);
            out[pos++] = (uint8_t)((plen >> 16) & 0xFF);
            out[pos++] = (uint8_t)((plen >> 24) & 0xFF);
            if (plen > 0) {
                memcpy(out + pos, rp, plen);
                pos += plen;
            }
            w->overflow_root_idx++;
        }
        if (w->overflow_root_idx >= w->root_count) {
            w->overflowed = 0;
            w->overflow_root_idx = 0;
            popped_latest = w->latest_id;
        }
    } else {
        while (w->head) {
            MmpFsEventNode *node = w->head;
            size_t need = 1 + 4 + node->path_len;
            if (pos + need > out_len) {
                if (pos == 8) {
                    // Single path too large for buffer; drop it so we don't stall
                    if (node->id > popped_latest) popped_latest = node->id;
                    w->head = node->next;
                    if (!w->head) w->tail = NULL;
                    w->queued--;
                    free(node->path);
                    free(node);
                }
                break;
            }
            w->head = node->next;
            if (!w->head) w->tail = NULL;
            w->queued--;
            if (node->id > popped_latest) popped_latest = node->id;

            out[pos++] = node->kind;
            uint32_t plen = (uint32_t)node->path_len;
            out[pos++] = (uint8_t)(plen & 0xFF);
            out[pos++] = (uint8_t)((plen >> 8) & 0xFF);
            out[pos++] = (uint8_t)((plen >> 16) & 0xFF);
            out[pos++] = (uint8_t)((plen >> 24) & 0xFF);
            if (plen > 0) {
                memcpy(out + pos, node->path, plen);
                pos += plen;
            }
            free(node->path);
            free(node);
        }
    }

    for (int b = 0; b < 8; b++) {
        out[b] = (uint8_t)((popped_latest >> (b * 8)) & 0xFF);
    }
    pthread_mutex_unlock(&w->mu);
    return (int64_t)pos;
}

void mmp_fsevents_stop(uint64_t handle) {
    if (handle == 0) return;
    MmpFsWatcher *w = (MmpFsWatcher *)(uintptr_t)handle;
    pthread_mutex_lock(&w->mu);
    CFRunLoopRef rl = w->run_loop;
    CFRunLoopSourceRef src = w->stop_source;
    pthread_mutex_unlock(&w->mu);
    if (src && rl) {
        CFRunLoopSourceSignal(src);
        CFRunLoopWakeUp(rl);
    }
    pthread_join(w->thread, NULL);
    if (src) CFRelease(src);
    if (rl) CFRelease(rl);
    while (w->head) {
        MmpFsEventNode *next = w->head->next;
        free(w->head->path);
        free(w->head);
        w->head = next;
    }
    for (size_t i = 0; i < w->root_count; i++) free(w->roots[i]);
    free(w->roots);
    pthread_cond_destroy(&w->ready_cv);
    pthread_mutex_destroy(&w->mu);
    free(w);
}

// ---------------------------------------------------------------------------
// macOS DiskArbitration volume monitor (atomic dirty flag)
// ---------------------------------------------------------------------------

typedef struct MmpVolMonitor {
    pthread_mutex_t mu;
    pthread_cond_t ready_cv;
    int started;
    int ok;
    int dirty;
    CFRunLoopRef run_loop;
    CFRunLoopSourceRef stop_source;
    pthread_t thread;
} MmpVolMonitor;

static void vol_mark_dirty(void *info) {
    MmpVolMonitor *m = (MmpVolMonitor *)info;
    pthread_mutex_lock(&m->mu);
    m->dirty = 1;
    pthread_mutex_unlock(&m->mu);
}

static void vol_appeared_cb(DADiskRef disk, void *info) {
    CFDictionaryRef desc = DADiskCopyDescription(disk);
    if (!desc) return;
    const void *path = CFDictionaryGetValue(desc, kDADiskDescriptionVolumePathKey);
    int mounted = (path != NULL);
    CFRelease(desc);
    if (mounted) vol_mark_dirty(info);
}

static void vol_changed_cb(DADiskRef disk, CFArrayRef keys, void *info) {
    (void)disk;
    (void)keys;
    vol_mark_dirty(info);
}

static void vol_disappeared_cb(DADiskRef disk, void *info) {
    (void)disk;
    vol_mark_dirty(info);
}

static void vol_stop_perform(void *info) {
    (void)info;
    CFRunLoopStop(CFRunLoopGetCurrent());
}

static void *vol_thread_main(void *arg) {
    MmpVolMonitor *m = (MmpVolMonitor *)arg;
    DASessionRef session = DASessionCreate(NULL);
    if (!session) {
        pthread_mutex_lock(&m->mu);
        m->started = 1;
        m->ok = 0;
        pthread_cond_signal(&m->ready_cv);
        pthread_mutex_unlock(&m->mu);
        return NULL;
    }
    CFRunLoopSourceContext sctx;
    memset(&sctx, 0, sizeof(sctx));
    sctx.perform = vol_stop_perform;
    CFRunLoopSourceRef stop_src = CFRunLoopSourceCreate(NULL, 0, &sctx);
    if (!stop_src) {
        CFRelease(session);
        pthread_mutex_lock(&m->mu);
        m->started = 1;
        m->ok = 0;
        pthread_cond_signal(&m->ready_cv);
        pthread_mutex_unlock(&m->mu);
        return NULL;
    }

    CFRunLoopRef rl = CFRunLoopGetCurrent();
    DARegisterDiskAppearedCallback(session, kDADiskDescriptionMatchVolumeMountable, vol_appeared_cb, m);
    DARegisterDiskDescriptionChangedCallback(session, kDADiskDescriptionMatchVolumeMountable, kDADiskDescriptionWatchVolumePath, vol_changed_cb, m);
    DARegisterDiskDisappearedCallback(session, kDADiskDescriptionMatchVolumeMountable, vol_disappeared_cb, m);
    DASessionScheduleWithRunLoop(session, rl, kCFRunLoopDefaultMode);
    CFRunLoopAddSource(rl, stop_src, kCFRunLoopDefaultMode);

    pthread_mutex_lock(&m->mu);
    m->run_loop = rl;
    m->stop_source = stop_src;
    CFRetain(rl);
    CFRetain(stop_src);
    m->started = 1;
    m->ok = 1;
    pthread_cond_signal(&m->ready_cv);
    pthread_mutex_unlock(&m->mu);

    CFRunLoopRun();

    CFRunLoopSourceInvalidate(stop_src);
    CFRelease(stop_src);
    DAUnregisterCallback(session, (void *)vol_appeared_cb, m);
    DAUnregisterCallback(session, (void *)vol_changed_cb, m);
    DAUnregisterCallback(session, (void *)vol_disappeared_cb, m);
    DASessionUnscheduleFromRunLoop(session, rl, kCFRunLoopDefaultMode);
    CFRelease(session);
    return NULL;
}

uint64_t mmp_volume_monitor_start(void) {
    MmpVolMonitor *m = (MmpVolMonitor *)calloc(1, sizeof(MmpVolMonitor));
    if (!m) return 0;
    pthread_mutex_init(&m->mu, NULL);
    pthread_cond_init(&m->ready_cv, NULL);
    if (pthread_create(&m->thread, NULL, vol_thread_main, m) != 0) {
        pthread_cond_destroy(&m->ready_cv);
        pthread_mutex_destroy(&m->mu);
        free(m);
        return 0;
    }
    pthread_mutex_lock(&m->mu);
    while (!m->started) {
        pthread_cond_wait(&m->ready_cv, &m->mu);
    }
    int ok = m->ok;
    pthread_mutex_unlock(&m->mu);
    if (!ok) {
        pthread_join(m->thread, NULL);
        pthread_cond_destroy(&m->ready_cv);
        pthread_mutex_destroy(&m->mu);
        free(m);
        return 0;
    }
    return (uint64_t)(uintptr_t)m;
}

int32_t mmp_volume_monitor_poll(uint64_t handle) {
    if (handle == 0) return 0;
    MmpVolMonitor *m = (MmpVolMonitor *)(uintptr_t)handle;
    pthread_mutex_lock(&m->mu);
    int d = m->dirty;
    m->dirty = 0;
    pthread_mutex_unlock(&m->mu);
    return d;
}

void mmp_volume_monitor_stop(uint64_t handle) {
    if (handle == 0) return;
    MmpVolMonitor *m = (MmpVolMonitor *)(uintptr_t)handle;
    pthread_mutex_lock(&m->mu);
    CFRunLoopRef rl = m->run_loop;
    CFRunLoopSourceRef src = m->stop_source;
    pthread_mutex_unlock(&m->mu);
    if (src && rl) {
        CFRunLoopSourceSignal(src);
        CFRunLoopWakeUp(rl);
    }
    pthread_join(m->thread, NULL);
    if (src) CFRelease(src);
    if (rl) CFRelease(rl);
    pthread_cond_destroy(&m->ready_cv);
    pthread_mutex_destroy(&m->mu);
    free(m);
}

#else

uint64_t mmp_fsevents_current_id(void) { return 0; }
uint64_t mmp_fsevents_start(const uint8_t *paths_nul, size_t paths_len, uint64_t since_id) {
    (void)paths_nul; (void)paths_len; (void)since_id; return 0;
}
int64_t mmp_fsevents_poll(uint64_t handle, uint8_t *out, size_t out_len) {
    (void)handle; (void)out; (void)out_len; return 0;
}
void mmp_fsevents_stop(uint64_t handle) { (void)handle; }
uint64_t mmp_volume_monitor_start(void) { return 0; }
int32_t mmp_volume_monitor_poll(uint64_t handle) { (void)handle; return 0; }
void mmp_volume_monitor_stop(uint64_t handle) { (void)handle; }

#endif
