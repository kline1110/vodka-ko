/*
 * vodka_ko.exe - VODKA Korean runner.
 *
 *  - Set as the launcher's "VODKA Executable": the launcher starts this file,
 *    which starts vodka_ko_core.exe (Korean F10 menu) when it matches the
 *    installed VODKA version, else vodka.exe, with the same arguments,
 *    environment and console handles. It remembers the last launch
 *    (vodka_ko_launch.txt).
 *  - Double-clicked (no arguments): plays again with the last launch's
 *    settings, with paths moved to where the folder is now, and fixes the
 *    launcher's saved paths after the folder was moved or renamed.
 *
 * Freestanding Win32 C (no CRT). Build: see build.sh.
 */
typedef unsigned short WCHAR;
typedef unsigned long DWORD;
typedef int BOOL;
typedef void *HANDLE;
typedef unsigned long long SIZE_T;
typedef long LONG;
typedef unsigned char BYTE;
#ifndef NULL
#define NULL ((void *)0)
#endif
#define TRUE 1
#define FALSE 0
#ifndef KO_TEST
#define WINAPI __stdcall
#endif
#define INVALID_HANDLE_VALUE ((HANDLE)(long long)-1)

typedef struct {
    DWORD cb; WCHAR *lpReserved; WCHAR *lpDesktop; WCHAR *lpTitle;
    DWORD dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
    unsigned short wShowWindow, cbReserved2; BYTE *lpReserved2;
    HANDLE hStdInput, hStdOutput, hStdError;
} STARTUPINFOW;
typedef struct { HANDLE hProcess, hThread; DWORD dwProcessId, dwThreadId; } PROCESS_INFORMATION;
typedef struct { DWORD nLength; void *lpSecurityDescriptor; BOOL bInheritHandle; } SECURITY_ATTRIBUTES;

#ifndef KO_TEST
__declspec(dllimport) WCHAR *WINAPI GetCommandLineW(void);
__declspec(dllimport) DWORD WINAPI GetModuleFileNameW(HANDLE, WCHAR *, DWORD);
__declspec(dllimport) HANDLE WINAPI CreateFileW(const WCHAR *, DWORD, DWORD, SECURITY_ATTRIBUTES *, DWORD, DWORD, HANDLE);
__declspec(dllimport) BOOL WINAPI ReadFile(HANDLE, void *, DWORD, DWORD *, void *);
__declspec(dllimport) BOOL WINAPI WriteFile(HANDLE, const void *, DWORD, DWORD *, void *);
__declspec(dllimport) BOOL WINAPI CloseHandle(HANDLE);
__declspec(dllimport) BOOL WINAPI GetFileSizeEx(HANDLE, long long *);
__declspec(dllimport) WCHAR *WINAPI GetEnvironmentStringsW(void);
__declspec(dllimport) BOOL WINAPI FreeEnvironmentStringsW(WCHAR *);
__declspec(dllimport) BOOL WINAPI SetEnvironmentVariableW(const WCHAR *, const WCHAR *);
__declspec(dllimport) DWORD WINAPI GetEnvironmentVariableW(const WCHAR *, WCHAR *, DWORD);
__declspec(dllimport) BOOL WINAPI CreateProcessW(const WCHAR *, WCHAR *, void *, void *, BOOL, DWORD, void *, const WCHAR *, STARTUPINFOW *, PROCESS_INFORMATION *);
__declspec(dllimport) DWORD WINAPI WaitForSingleObject(HANDLE, DWORD);
__declspec(dllimport) BOOL WINAPI GetExitCodeProcess(HANDLE, DWORD *);
__declspec(dllimport) void WINAPI ExitProcess(DWORD);
__declspec(dllimport) HANDLE WINAPI CreateJobObjectW(void *, const WCHAR *);
__declspec(dllimport) BOOL WINAPI SetInformationJobObject(HANDLE, int, void *, DWORD);
__declspec(dllimport) BOOL WINAPI AssignProcessToJobObject(HANDLE, HANDLE);
__declspec(dllimport) DWORD WINAPI ResumeThread(HANDLE);
__declspec(dllimport) HANDLE WINAPI GetStdHandle(DWORD);
__declspec(dllimport) DWORD WINAPI GetFileAttributesW(const WCHAR *);
__declspec(dllimport) BOOL WINAPI MoveFileExW(const WCHAR *, const WCHAR *, DWORD);
__declspec(dllimport) HANDLE WINAPI GetProcessHeap(void);
__declspec(dllimport) void *WINAPI HeapAlloc(HANDLE, DWORD, SIZE_T);
__declspec(dllimport) BOOL WINAPI HeapFree(HANDLE, DWORD, void *);
__declspec(dllimport) int WINAPI MultiByteToWideChar(unsigned, DWORD, const char *, int, WCHAR *, int);
__declspec(dllimport) int WINAPI WideCharToMultiByte(unsigned, DWORD, const WCHAR *, int, char *, int, const char *, BOOL *);
__declspec(dllimport) DWORD WINAPI GetCurrentDirectoryW(DWORD, WCHAR *);
__declspec(dllimport) int WINAPI MessageBoxW(HANDLE, const WCHAR *, const WCHAR *, unsigned);
__declspec(dllimport) LONG WINAPI RegOpenKeyExW(HANDLE, const WCHAR *, DWORD, DWORD, HANDLE *);
__declspec(dllimport) LONG WINAPI RegCreateKeyExW(HANDLE, const WCHAR *, DWORD, WCHAR *, DWORD, DWORD, void *, HANDLE *, DWORD *);
__declspec(dllimport) LONG WINAPI RegQueryValueExW(HANDLE, const WCHAR *, DWORD *, DWORD *, BYTE *, DWORD *);
__declspec(dllimport) LONG WINAPI RegSetValueExW(HANDLE, const WCHAR *, DWORD, DWORD, const BYTE *, DWORD);
__declspec(dllimport) LONG WINAPI RegCloseKey(HANDLE);

int _fltused = 0;
void *memset(void *d, int c, SIZE_T n) { volatile BYTE *p = d; while (n--) *p++ = (BYTE)c; return d; }
void *memcpy(void *d, const void *s, SIZE_T n) { volatile BYTE *p = d; const BYTE *q = s; while (n--) *p++ = *q++; return d; }
#endif

#define GENERIC_READ 0x80000000u
#define GENERIC_WRITE 0x40000000u
#define FILE_SHARE_RW 3
#define OPEN_EXISTING 3
#define CREATE_ALWAYS 2
#define FILE_ATTR_NORMAL 0x80
#define INVALID_ATTR 0xFFFFFFFFu
#define CP_UTF8 65001
#define HKCU ((HANDLE)(long long)(int)0x80000001)
#define KEY_READ 0x20019
#define KEY_WRITE 0x20006
#define REG_SZ 1
#define MB_ICONINFO 0x40
#define MB_ICONWARN 0x30

static HANDLE heap;
static void *alloc(SIZE_T n) { return HeapAlloc(heap, 8 /* zero */, n); }

/* ---- wide strings ---- */
static int wlen(const WCHAR *s) { int n = 0; while (s[n]) n++; return n; }
static WCHAR wlow(WCHAR c) { return (c >= 'A' && c <= 'Z') ? (WCHAR)(c + 32) : c; }
static int wieq_n(const WCHAR *a, const WCHAR *b, int n) {
    for (int i = 0; i < n; i++) {
        if (!a[i] || !b[i]) return 0;
        if (wlow(a[i]) != wlow(b[i])) return 0;
    }
    return 1;
}
static int wieq(const WCHAR *a, const WCHAR *b) { int n = wlen(a); return n == wlen(b) && wieq_n(a, b, n); }
static WCHAR *wdup(const WCHAR *s, int n) { WCHAR *r = alloc((SIZE_T)(n + 1) * 2); for (int i = 0; i < n; i++) r[i] = s[i]; r[n] = 0; return r; }
static WCHAR *wcat3(const WCHAR *a, const WCHAR *b, const WCHAR *c) {
    int la = wlen(a), lb = wlen(b), lc = c ? wlen(c) : 0;
    WCHAR *r = alloc((SIZE_T)(la + lb + lc + 1) * 2);
    for (int i = 0; i < la; i++) r[i] = a[i];
    for (int i = 0; i < lb; i++) r[la + i] = b[i];
    for (int i = 0; i < lc; i++) r[la + lb + i] = c[i];
    return r;
}
static int boundary(WCHAR c) { return c == 0 || c == '\\' || c == '/' || c == '"' || c == ';'; }
/* Every `from` (case-insensitive) that ends at a path boundary, replaced by `to`. */
static WCHAR *wrebase(const WCHAR *s, const WCHAR *from, const WCHAR *to) {
    int ls = wlen(s), lf = wlen(from), lt = wlen(to);
    if (!lf) return wdup(s, ls);
    WCHAR *r = alloc((SIZE_T)(ls * (lt > lf ? lt : lf) / (lf ? lf : 1) + ls + lt + 2) * 2);
    int o = 0;
    for (int i = 0; i < ls;) {
        if (i + lf <= ls && wieq_n(s + i, from, lf) && boundary(s[i + lf]) && (i == 0 || !((s[i-1] >= 'A' && s[i-1] <= 'Z') || (s[i-1] >= 'a' && s[i-1] <= 'z')))) {
            for (int k = 0; k < lt; k++) r[o++] = to[k];
            i += lf;
        } else r[o++] = s[i++];
    }
    r[o] = 0;
    return r;
}
static int exists(const WCHAR *p) { return GetFileAttributesW(p) != INVALID_ATTR; }

/* ---- files ---- */
static char *read_all(const WCHAR *path, int *len) {
    HANDLE h = CreateFileW(path, GENERIC_READ, FILE_SHARE_RW, NULL, OPEN_EXISTING, FILE_ATTR_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE) return NULL;
    long long size = 0;
    GetFileSizeEx(h, &size);
    if (size < 0 || size > 0x7FFFFFF0) { CloseHandle(h); return NULL; }
    char *buf = alloc((SIZE_T)size + 1);
    DWORD got = 0, total = 0;
    while (total < (DWORD)size && ReadFile(h, buf + total, (DWORD)size - total, &got, NULL) && got) total += got;
    CloseHandle(h);
    buf[total] = 0;
    if (len) *len = (int)total;
    return buf;
}
static int write_all(const WCHAR *path, const char *data, int n) {
    WCHAR *tmp = wcat3(path, L".new", NULL);
    HANDLE h = CreateFileW(tmp, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTR_NORMAL, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    DWORD put = 0;
    BOOL ok = WriteFile(h, data, (DWORD)n, &put, NULL) && put == (DWORD)n;
    CloseHandle(h);
    return ok && MoveFileExW(tmp, path, 1 /* replace */ | 8 /* write through */);
}
static WCHAR *utf8_to_w(const char *s, int n) {
    int m = MultiByteToWideChar(CP_UTF8, 0, s, n, NULL, 0);
    WCHAR *r = alloc((SIZE_T)(m + 1) * 2);
    MultiByteToWideChar(CP_UTF8, 0, s, n, r, m);
    r[m] = 0;
    return r;
}
static char *w_to_utf8(const WCHAR *s, int *n) {
    int m = WideCharToMultiByte(CP_UTF8, 0, s, -1, NULL, 0, NULL, NULL);
    char *r = alloc((SIZE_T)m + 1);
    WideCharToMultiByte(CP_UTF8, 0, s, -1, r, m, NULL, NULL);
    if (n) *n = m - 1;
    return r;
}

/* ---- growing UTF-16 text buffer ---- */
typedef struct { WCHAR *p; int n, cap; } Buf;
static void bput(Buf *b, const WCHAR *s, int n) {
    if (n < 0) n = wlen(s);
    if (b->n + n + 1 > b->cap) {
        int cap = (b->cap ? b->cap * 2 : 4096); while (cap < b->n + n + 1) cap *= 2;
        WCHAR *p = alloc((SIZE_T)cap * 2);
        for (int i = 0; i < b->n; i++) p[i] = b->p[i];
        if (b->p) HeapFree(heap, 0, b->p);
        b->p = p; b->cap = cap;
    }
    for (int i = 0; i < n; i++) b->p[b->n++] = s[i];
    b->p[b->n] = 0;
}

/* ---- paths ---- */
static WCHAR *root;      /* folder of this exe, no trailing slash */
static WCHAR *self_path; /* this exe */
static WCHAR *in_root(const WCHAR *name) { return wcat3(root, L"\\", name); }

/* The installed VODKA version from CHANGELOG.md's first "## x.y.z" line. */
static char ver[64];
static void read_version(void) {
    int n = 0;
    char *t = read_all(in_root(L"CHANGELOG.md"), &n);
    if (!t) return;
    for (int i = 0; i + 3 < n; i++) {
        if ((i == 0 || t[i - 1] == '\n') && t[i] == '#' && t[i + 1] == '#' && t[i + 2] == ' ') {
            int j = i + 3, k = 0;
            if (t[j] == 'v') j++;
            while (j < n && k < 60 && t[j] != ' ' && t[j] != '\r' && t[j] != '\n') ver[k++] = t[j++];
            ver[k] = 0;
            if (k && t[i + 3] >= '0' && t[i + 3] <= '9') return;
            ver[0] = 0;
        }
    }
}
/* Whether `exe` holds "VODKA-BUILD-ID:ko-v<ver>;" (the Korean build of this version). */
static int core_matches(const WCHAR *exe) {
    if (!ver[0]) return 1; /* no CHANGELOG.md to check against */
    char want[96]; const char *pre = "VODKA-BUILD-ID:ko-v"; int w = 0;
    for (const char *q = pre; *q; q++) want[w++] = *q;
    for (const char *q = ver; *q; q++) want[w++] = *q;
    want[w++] = ';'; want[w] = 0;
    int n = 0;
    char *t = read_all(exe, &n);
    if (!t) return 0;
    int found = 0;
    for (int i = 0; i + w <= n && !found; i++) {
        if (t[i] != 'V') continue;
        int k = 0; while (k < w && t[i + k] == want[k]) k++;
        if (k == w) found = 1;
    }
    HeapFree(heap, 0, t);
    return found;
}

static WCHAR *core;      /* the program to start */
static int core_is_ko;
static void pick_core(void) {
    WCHAR *ko = in_root(L"vodka_ko_core.exe");
    read_version();
    if (exists(ko) && core_matches(ko)) { core = ko; core_is_ko = 1; return; }
    core = in_root(L"vodka.exe");
}

/* Windows' graphics preference (Settings > Display > Graphics) is kept per
 * program path: give the Korean core the one vodka.exe or this file has. */
static void copy_gpu_preference(void) {
    if (!core_is_ko) return;
    HANDLE k;
    const WCHAR *sub = L"Software\\Microsoft\\DirectX\\UserGpuPreferences";
    if (RegOpenKeyExW(HKCU, sub, 0, KEY_READ | KEY_WRITE, &k) != 0) return;
    WCHAR *data = alloc(1024); DWORD type = 0, size = 1000;
    WCHAR *mine = alloc(1024); DWORD mtype = 0, msize = 1000;
    LONG have = RegQueryValueExW(k, core, NULL, &mtype, (BYTE *)mine, &msize);
    if (RegQueryValueExW(k, in_root(L"vodka.exe"), NULL, &type, (BYTE *)data, &size) != 0) {
        size = 1000;
        if (RegQueryValueExW(k, self_path, NULL, &type, (BYTE *)data, &size) != 0) { RegCloseKey(k); return; }
    }
    if (type == REG_SZ && (have != 0 || msize != size || !wieq(mine, data)))
        RegSetValueExW(k, core, 0, REG_SZ, (BYTE *)data, size);
    RegCloseKey(k);
}

/* ---- the remembered launch ---- */
static WCHAR *rec_path(void) { return in_root(L"vodka_ko_launch.txt"); }

static void save_launch(const WCHAR *args) {
    Buf b = {0};
    bput(&b, L"VODKA-KO-LAUNCH 1\r\nROOT=", -1); bput(&b, root, -1);
    WCHAR *cwd = alloc(2 * 1100); GetCurrentDirectoryW(1090, cwd);
    bput(&b, L"\r\nCWD=", -1); bput(&b, cwd, -1);
    bput(&b, L"\r\nARGS=", -1); bput(&b, args, -1);
    WCHAR *env = GetEnvironmentStringsW();
    for (WCHAR *e = env; *e; e += wlen(e) + 1) {
        int larp = wieq_n(e, L"LARP_", 5), nocolor = wieq_n(e, L"NO_COLOR=", 9);
        if (!larp && !nocolor) continue;
        int bad = 0; for (WCHAR *c = e; *c; c++) if (*c == '\r' || *c == '\n') bad = 1;
        if (bad) continue;
        bput(&b, L"\r\nENV=", -1); bput(&b, e, -1);
    }
    FreeEnvironmentStringsW(env);
    bput(&b, L"\r\n", -1);
    int n = 0; char *u = w_to_utf8(b.p, &n);
    write_all(rec_path(), u, n);
}

typedef struct { WCHAR *root, *cwd, *args; WCHAR **env; int nenv; } Launch;
static int load_launch(Launch *l) {
    int n = 0; char *t = read_all(rec_path(), &n);
    if (!t) return 0;
    WCHAR *w = utf8_to_w(t, n);
    int lines = 1; for (WCHAR *c = w; *c; c++) if (*c == '\n') lines++;
    l->env = alloc(sizeof(WCHAR *) * (SIZE_T)lines); l->nenv = 0; l->root = l->cwd = l->args = NULL;
    int ok = 0;
    for (WCHAR *s = w; *s;) {
        WCHAR *e = s; while (*e && *e != '\n') e++;
        WCHAR *end = e; if (end > s && end[-1] == '\r') end--;
        int len = (int)(end - s);
        WCHAR *line = wdup(s, len);
        if (wieq_n(line, L"VODKA-KO-LAUNCH ", 16)) ok = 1;
        else if (wieq_n(line, L"ROOT=", 5)) l->root = line + 5;
        else if (wieq_n(line, L"CWD=", 4)) l->cwd = line + 4;
        else if (wieq_n(line, L"ARGS=", 5)) l->args = line + 5;
        else if (wieq_n(line, L"ENV=", 4)) l->env[l->nenv++] = line + 4;
        s = *e ? e + 1 : e;
    }
    return ok && l->root && l->args;
}

/* ---- the launcher's saved settings ---- */
/* JSON for a path: backslashes doubled (serde_json writes other characters as they are). */
static WCHAR *json_esc(const WCHAR *s) {
    Buf b = {0};
    for (; *s; s++) { if (*s == '\\' || *s == '"') bput(&b, L"\\", 1); bput(&b, s, 1); }
    if (!b.p) bput(&b, L"", 0);
    return b.p;
}
static WCHAR *json_unesc(const WCHAR *s, int n) {
    Buf b = {0};
    for (int i = 0; i < n; i++) { if (s[i] == '\\' && i + 1 < n) i++; bput(&b, s + i, 1); }
    if (!b.p) bput(&b, L"", 0);
    return b.p;
}
/* The string value of `"key": "..."` in `j`, unescaped, or NULL. */
static WCHAR *json_get(const WCHAR *j, const WCHAR *key, int *at, int *len) {
    WCHAR *pat = wcat3(L"\"", key, L"\"");
    int lp = wlen(pat), lj = wlen(j);
    for (int i = 0; i + lp < lj; i++) {
        if (!wieq_n(j + i, pat, lp)) continue;
        int k = i + lp;
        while (j[k] == ' ' || j[k] == '\t' || j[k] == '\r' || j[k] == '\n') k++;
        if (j[k] != ':') continue;
        k++;
        while (j[k] == ' ' || j[k] == '\t' || j[k] == '\r' || j[k] == '\n') k++;
        if (j[k] != '"') return NULL;
        int s = ++k;
        while (j[k] && j[k] != '"') { if (j[k] == '\\' && j[k + 1]) k++; k++; }
        if (at) *at = s;
        if (len) *len = k - s;
        return json_unesc(j + s, k - s);
    }
    return NULL;
}
static WCHAR *dir_of(const WCHAR *p) {
    int n = wlen(p);
    while (n > 0 && p[n - 1] != '\\' && p[n - 1] != '/') n--;
    if (n > 0) n--;
    return wdup(p, n);
}
static WCHAR *config_path(void) {
    WCHAR *portable = in_root(L"launcher-config.json");
    if (exists(portable) || exists(in_root(L"vodka-portable.txt"))) return portable;
    WCHAR *app = alloc(2 * 1100);
    if (!GetEnvironmentVariableW(L"APPDATA", app, 1090)) return NULL;
    return wcat3(app, L"\\app.skuza.vodka\\launcher-config.json", NULL);
}

/* After the folder moved or was renamed: the launcher's saved paths under the
 * old folder are moved to this one, and its VODKA Executable is set to this
 * file. Returns 1 when the file was changed. */
static int fix_config(const WCHAR *old_root) {
    WCHAR *cfg = config_path();
    if (!cfg) return 0;
    int n = 0; char *t = read_all(cfg, &n);
    if (!t) return 0;
    WCHAR *j = utf8_to_w(t, n);
    WCHAR *orig = wdup(j, wlen(j));
    WCHAR *exe = json_get(j, L"larpExe", NULL, NULL);
    WCHAR *olds[2] = { (WCHAR *)old_root, exe && exe[0] ? dir_of(exe) : NULL };
    for (int i = 0; i < 2; i++) {
        WCHAR *o = olds[i];
        if (!o || !o[0] || wieq(o, root)) continue;
        /* A folder still there is another install: leave its paths alone. */
        if (i == 1 && exists(exe)) continue;
        j = wrebase(j, json_esc(o), json_esc(root));
    }
    int at = 0, len = 0;
    WCHAR *now = json_get(j, L"larpExe", &at, &len);
    if (now && (now[0] == 0 || wieq(now, in_root(L"vodka.exe")) || !exists(now))) {
        Buf b = {0};
        bput(&b, j, at); bput(&b, json_esc(self_path), -1); bput(&b, j + at + len, -1);
        j = b.p;
    }
    if (wieq(j, orig)) return 0;
    int m = 0; char *u = w_to_utf8(j, &m);
    WCHAR *bak = wcat3(cfg, L".ko-backup", NULL);
    if (!exists(bak)) write_all(bak, t, n);
    return write_all(cfg, u, m);
}

/* ---- starting the program ---- */
static DWORD start(const WCHAR *args, const WCHAR *cwd, HANDLE out, int console_handles) {
    WCHAR *cmd = wcat3(L"\"", core, L"\"");
    if (args && args[0]) cmd = wcat3(cmd, L" ", args);
    STARTUPINFOW si; memset(&si, 0, sizeof si); si.cb = sizeof si;
    si.dwFlags = 0x100; /* STARTF_USESTDHANDLES */
    if (console_handles) {
        si.hStdInput = GetStdHandle((DWORD)-10);
        si.hStdOutput = GetStdHandle((DWORD)-11);
        si.hStdError = GetStdHandle((DWORD)-12);
    } else {
        si.hStdInput = NULL; si.hStdOutput = out; si.hStdError = out;
    }
    PROCESS_INFORMATION pi; memset(&pi, 0, sizeof pi);
    DWORD flags = 0x08000000 /* CREATE_NO_WINDOW */ | 0x4 /* CREATE_SUSPENDED */ | 0x400 /* UNICODE_ENVIRONMENT */;
    if (cwd && !exists(cwd)) cwd = root;
    if (!CreateProcessW(core, cmd, NULL, NULL, TRUE, flags, NULL, cwd ? cwd : root, &si, &pi)) return 0xFFFFFFFF;
    /* The program goes when this one is ended (the launcher's Stop). */
    HANDLE job = CreateJobObjectW(NULL, NULL);
    if (job) {
        BYTE info[144]; memset(info, 0, sizeof info);
        *(DWORD *)(info + 16) = 0x2000; /* JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE */
        if (SetInformationJobObject(job, 9, info, sizeof info)) AssignProcessToJobObject(job, pi.hProcess);
    }
    ResumeThread(pi.hThread);
    CloseHandle(pi.hThread);
    WaitForSingleObject(pi.hProcess, 0xFFFFFFFF);
    DWORD code = 1;
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hProcess);
    return code;
}

/* The command line after this program's own name. */
static WCHAR *args_of(WCHAR *cl) {
    if (*cl == '"') { cl++; while (*cl && *cl != '"') cl++; if (*cl) cl++; }
    else while (*cl && *cl != ' ' && *cl != '\t') cl++;
    while (*cl == ' ' || *cl == '\t') cl++;
    return cl;
}
static int starts_with_run(const WCHAR *a) {
    return wieq_n(a, L"run", 3) && (a[3] == ' ' || a[3] == '\t' || a[3] == 0);
}

static const WCHAR *TITLE = L"VODKA 한글 실행기";

void WINAPI entry(void) {
    heap = GetProcessHeap();
    WCHAR *me = alloc(2 * 1100);
    GetModuleFileNameW(NULL, me, 1090);
    self_path = me;
    root = dir_of(me);
    pick_core();
    copy_gpu_preference();
    if (!exists(core)) {
        MessageBoxW(NULL, L"이 폴더에 vodka.exe가 없습니다.\nvodka_ko.exe는 vodka.exe와 같은 폴더에 두세요.", TITLE, MB_ICONWARN);
        ExitProcess(1);
    }
    WCHAR *args = args_of(GetCommandLineW());

    if (args[0]) {
        /* Started by the launcher (or a command line): pass everything on. */
        if (starts_with_run(args)) save_launch(args);
        ExitProcess(start(args, NULL, NULL, 1));
    }

    /* Double-clicked: play with the last launch's settings. */
    Launch l;
    int have = load_launch(&l);
    int fixed = fix_config(have ? l.root : NULL);
    if (!have) {
        MessageBoxW(NULL,
            fixed ? L"런처의 VODKA 실행 파일을 vodka_ko.exe로 설정했습니다.\n\n"
                    L"런처(vodka-launcher.exe)에서 한 번 플레이하면 그 설정이 저장되고,\n"
                    L"그다음부터 vodka_ko.exe를 더블클릭해 바로 실행할 수 있습니다."
                  : L"아직 저장된 실행 설정이 없습니다.\n\n"
                    L"런처(vodka-launcher.exe)의 Settings > Game & Paths에서\n"
                    L"VODKA 실행 파일을 vodka_ko.exe로 지정하고 한 번 플레이해 주세요.\n"
                    L"그다음부터 vodka_ko.exe를 더블클릭해 바로 실행할 수 있습니다.",
            TITLE, MB_ICONINFO);
        ExitProcess(0);
    }
    const WCHAR *old = l.root;
    WCHAR *argv = wrebase(l.args, old, root);
    WCHAR *cwd = l.cwd ? wrebase(l.cwd, old, root) : NULL;
    for (int i = 0; i < l.nenv; i++) {
        WCHAR *e = wrebase(l.env[i], old, root);
        int k = 0; while (e[k] && e[k] != '=') k++;
        if (!e[k] || k == 0) continue;
        e[k] = 0;
        SetEnvironmentVariableW(e, e + k + 1);
    }
    if (!wieq(old, root)) {
        /* Remember the new place so the next start needs no moving. */
        Buf b = {0};
        bput(&b, L"VODKA-KO-LAUNCH 1\r\nROOT=", -1); bput(&b, root, -1);
        if (cwd) { bput(&b, L"\r\nCWD=", -1); bput(&b, cwd, -1); }
        bput(&b, L"\r\nARGS=", -1); bput(&b, argv, -1);
        for (int i = 0; i < l.nenv; i++) { bput(&b, L"\r\nENV=", -1); bput(&b, wrebase(l.env[i], old, root), -1); }
        bput(&b, L"\r\n", -1);
        int n = 0; char *u = w_to_utf8(b.p, &n);
        write_all(rec_path(), u, n);
    }
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE };
    HANDLE log = CreateFileW(in_root(L"vodka_ko_direct.log"), GENERIC_WRITE, 1, &sa, CREATE_ALWAYS, FILE_ATTR_NORMAL, NULL);
    if (log == INVALID_HANDLE_VALUE) log = NULL;
    if (log) {
        Buf h = {0};
        bput(&h, L"vodka_ko: ", -1); bput(&h, core, -1);
        bput(&h, core_is_ko ? L" (Korean)\r\n" : L" (English: no vodka_ko_core.exe for this version)\r\n", -1);
        int n = 0; char *u = w_to_utf8(h.p, &n); DWORD put; WriteFile(log, u, (DWORD)n, &put, NULL);
    }
    DWORD code = start(argv, cwd, log, 0);
    if (code == 0xFFFFFFFF)
        MessageBoxW(NULL, L"게임을 시작하지 못했습니다.", TITLE, MB_ICONWARN);
    ExitProcess(code);
}
