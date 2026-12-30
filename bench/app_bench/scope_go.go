package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"flag"
	"fmt"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"runtime"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

type FileInfo struct {
	Path    string `json:"path"`
	Ext     string `json:"ext"`
	Size    int64  `json:"size"`
	IsText  int    `json:"is_text"`
	Loc     int    `json:"loc"`
	Code    int    `json:"code"`
	Blank   int    `json:"blank"`
	Comment int    `json:"comment"`
	Fns     int    `json:"fns"`
	Lemmas  int    `json:"lemmas"`
	Types   int    `json:"types"`
	Sha256  string `json:"sha256"`
	full    string
}

type ExtStat struct {
	Ext   string `json:"ext"`
	Files int    `json:"files"`
	Code  int    `json:"code"`
	Bytes int64  `json:"bytes"`
}

type DirStat struct {
	Dir   string `json:"dir"`
	Files int    `json:"files"`
	Code  int    `json:"code"`
	Fns   int    `json:"fns"`
}

type Overview struct {
	Engine         string    `json:"engine"`
	Root           string    `json:"root"`
	Cpus           int       `json:"cpus"`
	ScanUs         int64     `json:"scan_us"`
	ScanCount      int64     `json:"scan_count"`
	RequestsServed int64     `json:"requests_served"`
	TotalFiles     int       `json:"total_files"`
	TotalBytes     int64     `json:"total_bytes"`
	TotalLoc       int       `json:"total_loc"`
	TotalCode      int       `json:"total_code"`
	TotalFns       int       `json:"total_fns"`
	TotalLemmas    int       `json:"total_lemmas"`
	TotalTypes     int       `json:"total_types"`
	Extensions     []ExtStat `json:"extensions"`
	Directories    []DirStat `json:"directories"`
}

type SymbolItem struct {
	Kind string `json:"kind"`
	Name string `json:"name"`
	Line int    `json:"line"`
}

var skipDirs = map[string]bool{
	".git": true, "build": true, "node_modules": true, "target": true,
	".vs": true, "__pycache__": true, ".gemini": true,
}

var binExts = map[string]bool{
	"exe": true, "dll": true, "png": true, "jpg": true, "wasm": true,
	"obj": true, "pdb": true, "zip": true, "ico": true, "pdf": true,
}

var hashCommentExts = map[string]bool{
	"ps1": true, "py": true, "sh": true, "toml": true,
}

func startsKw(s, kw string) bool {
	if !strings.HasPrefix(s, kw) {
		return false
	}
	if len(s) == len(kw) {
		return true
	}
	c := s[len(kw)]
	return c == ' ' || c == '\t' || c == '('
}

func isIdent(c byte) bool {
	return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_'
}

func analyzeOne(f *FileInfo) {
	raw, err := os.ReadFile(f.full)
	if err != nil {
		raw = nil
	}
	sum := sha256.Sum256(raw)
	f.Sha256 = hex.EncodeToString(sum[:])
	if f.IsText == 0 {
		return
	}
	lim := len(raw)
	if lim > 512 {
		lim = 512
	}
	for i := 0; i < lim; i++ {
		if raw[i] == 0 {
			f.IsText = 0
			return
		}
	}
	isHashCmt := hashCommentExts[f.Ext]
	n := len(raw)
	pos := 0
	for pos < n {
		lstart := pos
		for pos < n && raw[pos] != '\n' {
			pos++
		}
		lend := pos
		if lend > lstart && raw[lend-1] == '\r' {
			lend--
		}
		if pos < n && raw[pos] == '\n' {
			pos++
		}
		f.Loc++
		p := lstart
		for p < lend && (raw[p] == ' ' || raw[p] == '\t') {
			p++
		}
		if p >= lend {
			f.Blank++
		} else if (p+1 < lend && raw[p] == '/' && raw[p+1] == '/') || (isHashCmt && raw[p] == '#') {
			f.Comment++
		} else {
			f.Code++
			line := string(raw[p:lend])
			if startsKw(line, "pub") {
				line = strings.TrimLeft(line[3:], " \t")
			}
			if startsKw(line, "fn") || startsKw(line, "func") || startsKw(line, "function") {
				f.Fns++
			} else if startsKw(line, "lemma") {
				f.Lemmas++
			} else if startsKw(line, "struct") || startsKw(line, "enum") || startsKw(line, "effect") || startsKw(line, "trait") {
				f.Types++
			}
		}
	}
}

type Snapshot struct {
	root       string
	files      []FileInfo
	byPath     map[string]int
	scanUs     int64
	scanCount  int64
	totalBytes int64
	totalLoc   int
	totalCode  int
	totalFns   int
	totalLem   int
	totalTypes int
	exts       []ExtStat
	dirs       []DirStat
}

func scanRepo(root string, prevCount int64) *Snapshot {
	t0 := time.Now()
	var files []FileInfo
	var walk func(absDir, relPrefix string, depth int)
	walk = func(absDir, relPrefix string, depth int) {
		if depth > 16 || len(files) >= 4000 {
			return
		}
		entries, err := os.ReadDir(absDir)
		if err != nil {
			return
		}
		for _, e := range entries {
			name := e.Name()
			if e.IsDir() {
				if !skipDirs[name] {
					subRel := name
					if relPrefix != "" {
						subRel = relPrefix + "/" + name
					}
					walk(filepath.Join(absDir, name), subRel, depth+1)
				}
			} else {
				info, err := e.Info()
				if err != nil {
					continue
				}
				rel := name
				if relPrefix != "" {
					rel = relPrefix + "/" + name
				}
				ext := "other"
				if idx := strings.LastIndexByte(name, '.'); idx >= 0 && idx+1 < len(name) {
					ext = strings.ToLower(name[idx+1:])
				}
				isTxt := 0
				if !binExts[ext] && info.Size() <= 2097152 {
					isTxt = 1
				}
				files = append(files, FileInfo{
					Path:   rel,
					Ext:    ext,
					Size:   info.Size(),
					IsText: isTxt,
					full:   filepath.Join(absDir, name),
				})
			}
		}
	}
	walk(root, "", 0)

	workers := runtime.NumCPU()
	if workers > len(files) && len(files) > 0 {
		workers = len(files)
	}
	if workers < 1 {
		workers = 1
	}
	var wg sync.WaitGroup
	n := len(files)
	for w := 0; w < workers; w++ {
		lo := n * w / workers
		hi := n * (w + 1) / workers
		wg.Add(1)
		go func(a, b int) {
			defer wg.Done()
			for i := a; i < b; i++ {
				analyzeOne(&files[i])
			}
		}(lo, hi)
	}
	wg.Wait()

	snap := &Snapshot{
		root:      root,
		files:     files,
		byPath:    make(map[string]int, len(files)),
		scanCount: prevCount + 1,
	}
	extMap := map[string]*ExtStat{}
	dirMap := map[string]*DirStat{}
	for i := range files {
		f := &files[i]
		snap.byPath[f.Path] = i
		snap.totalBytes += f.Size
		snap.totalLoc += f.Loc
		snap.totalCode += f.Code
		snap.totalFns += f.Fns
		snap.totalLem += f.Lemmas
		snap.totalTypes += f.Types

		es, ok := extMap[f.Ext]
		if !ok {
			es = &ExtStat{Ext: f.Ext}
			extMap[f.Ext] = es
		}
		es.Files++
		es.Code += f.Code
		es.Bytes += f.Size

		d := "(root)"
		if sl := strings.IndexByte(f.Path, '/'); sl >= 0 {
			d = f.Path[:sl]
		}
		ds, ok := dirMap[d]
		if !ok {
			ds = &DirStat{Dir: d}
			dirMap[d] = ds
		}
		ds.Files++
		ds.Code += f.Code
		ds.Fns += f.Fns
	}
	for _, es := range extMap {
		snap.exts = append(snap.exts, *es)
	}
	sort.Slice(snap.exts, func(i, j int) bool {
		if snap.exts[i].Code != snap.exts[j].Code {
			return snap.exts[i].Code > snap.exts[j].Code
		}
		return snap.exts[i].Files > snap.exts[j].Files
	})
	for _, ds := range dirMap {
		snap.dirs = append(snap.dirs, *ds)
	}
	sort.Slice(snap.dirs, func(i, j int) bool {
		return snap.dirs[i].Code > snap.dirs[j].Code
	})
	if len(snap.dirs) > 12 {
		snap.dirs = snap.dirs[:12]
	}
	snap.scanUs = time.Since(t0).Microseconds()
	return snap
}

func (s *Snapshot) overview(reqs int64) Overview {
	return Overview{
		Engine: "Go " + runtime.Version(), Root: s.root, Cpus: runtime.NumCPU(),
		ScanUs: s.scanUs, ScanCount: s.scanCount, RequestsServed: reqs,
		TotalFiles: len(s.files), TotalBytes: s.totalBytes, TotalLoc: s.totalLoc,
		TotalCode: s.totalCode, TotalFns: s.totalFns, TotalLemmas: s.totalLem,
		TotalTypes: s.totalTypes, Extensions: s.exts, Directories: s.dirs,
	}
}

func extractSymbols(raw []byte) []SymbolItem {
	var syms []SymbolItem
	n := len(raw)
	pos := 0
	lineNo := 0
	for pos < n {
		lstart := pos
		for pos < n && raw[pos] != '\n' {
			pos++
		}
		lend := pos
		if lend > lstart && raw[lend-1] == '\r' {
			lend--
		}
		if pos < n && raw[pos] == '\n' {
			pos++
		}
		lineNo++
		line := strings.TrimLeft(string(raw[lstart:lend]), " \t")
		if startsKw(line, "pub") {
			line = strings.TrimLeft(line[3:], " \t")
		}
		kind := ""
		kwLen := 0
		switch {
		case startsKw(line, "fn"):
			kind, kwLen = "fn", 2
		case startsKw(line, "func"):
			kind, kwLen = "fn", 4
		case startsKw(line, "function"):
			kind, kwLen = "fn", 8
		case startsKw(line, "lemma"):
			kind, kwLen = "lemma", 5
		case startsKw(line, "struct"):
			kind, kwLen = "struct", 6
		case startsKw(line, "enum"):
			kind, kwLen = "enum", 4
		case startsKw(line, "effect"):
			kind, kwLen = "effect", 6
		case startsKw(line, "trait"):
			kind, kwLen = "trait", 5
		}
		if kwLen > 0 {
			rest := strings.TrimLeft(line[kwLen:], " \t")
			end := 0
			for end < len(rest) && isIdent(rest[end]) {
				end++
			}
			if end > 0 {
				syms = append(syms, SymbolItem{Kind: kind, Name: rest[:end], Line: lineNo})
			}
		}
	}
	if syms == nil {
		syms = []SymbolItem{}
	}
	return syms
}

func main() {
	dir := flag.String("dir", "", "target dir")
	port := flag.Int("port", 8781, "port")
	scanOnly := flag.Bool("scan-only", false, "scan only")
	flag.Parse()

	root := *dir
	if root == "" {
		root, _ = os.Getwd()
	}
	var mu sync.RWMutex
	snap := scanRepo(root, 0)
	if *scanOnly {
		b, _ := json.Marshal(snap.overview(0))
		fmt.Println(string(b))
		return
	}

	var reqCount atomic.Int64
	mux := http.NewServeMux()
	mux.HandleFunc("/api/health", func(w http.ResponseWriter, r *http.Request) {
		reqs := reqCount.Add(1)
		mu.RLock()
		s := snap
		mu.RUnlock()
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		fmt.Fprintf(w, `{"status":"ok","engine":"Go","requests_served":%d,"total_files":%d,"scan_us":%d}`, reqs, len(s.files), s.scanUs)
	})
	mux.HandleFunc("/api/overview", func(w http.ResponseWriter, r *http.Request) {
		if r.Method != "GET" {
			w.WriteHeader(405)
			return
		}
		reqs := reqCount.Add(1)
		mu.RLock()
		ov := snap.overview(reqs)
		mu.RUnlock()
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		_ = json.NewEncoder(w).Encode(ov)
	})
	mux.HandleFunc("/api/rescan", func(w http.ResponseWriter, r *http.Request) {
		reqs := reqCount.Add(1)
		mu.Lock()
		snap = scanRepo(root, snap.scanCount)
		ov := snap.overview(reqs)
		mu.Unlock()
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		_ = json.NewEncoder(w).Encode(ov)
	})
	mux.HandleFunc("/api/files", func(w http.ResponseWriter, r *http.Request) {
		reqCount.Add(1)
		qv := strings.ToLower(r.URL.Query().Get("q"))
		extQ := r.URL.Query().Get("ext")
		dirQ := r.URL.Query().Get("dir")
		sortQ := r.URL.Query().Get("sort")
		mu.RLock()
		s := snap
		mu.RUnlock()
		out := make([]FileInfo, 0, len(s.files))
		for _, f := range s.files {
			if extQ != "" && extQ != "all" && f.Ext != extQ {
				continue
			}
			if dirQ != "" {
				if dirQ == "(root)" {
					if strings.Contains(f.Path, "/") {
						continue
					}
				} else if f.Path != dirQ && !strings.HasPrefix(f.Path, dirQ+"/") {
					continue
				}
			}
			if qv != "" && !strings.Contains(strings.ToLower(f.Path), qv) && !strings.Contains(f.Sha256, qv) {
				continue
			}
			out = append(out, f)
		}
		sort.Slice(out, func(i, j int) bool {
			switch sortQ {
			case "size":
				return out[i].Size > out[j].Size
			case "fns":
				return out[i].Fns > out[j].Fns
			case "name":
				return strings.ToLower(out[i].Path) < strings.ToLower(out[j].Path)
			default:
				if out[i].Code != out[j].Code {
					return out[i].Code > out[j].Code
				}
				if out[i].Loc != out[j].Loc {
					return out[i].Loc > out[j].Loc
				}
				return out[i].Size > out[j].Size
			}
		})
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		_ = json.NewEncoder(w).Encode(map[string]any{"total": len(s.files), "matched": len(out), "files": out})
	})
	mux.HandleFunc("/api/file", func(w http.ResponseWriter, r *http.Request) {
		reqCount.Add(1)
		p := r.URL.Query().Get("path")
		if p == "" {
			w.WriteHeader(400)
			return
		}
		if strings.HasPrefix(p, "/") || strings.HasPrefix(p, "\\") || strings.Contains(p, "..") || strings.Contains(p, ":") {
			w.WriteHeader(403)
			return
		}
		mu.RLock()
		s := snap
		mu.RUnlock()
		idx, ok := s.byPath[p]
		if !ok {
			w.WriteHeader(404)
			return
		}
		f := s.files[idx]
		raw, _ := os.ReadFile(f.full)
		syms := []SymbolItem{}
		content := "[Binary file preview omitted]"
		trunc := false
		if f.IsText != 0 {
			syms = extractSymbols(raw)
			if len(raw) > 262144 {
				trunc = true
				raw = raw[:262144]
			}
			content = string(raw)
		}
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		_ = json.NewEncoder(w).Encode(map[string]any{"meta": f, "symbols": syms, "truncated": trunc, "content": content})
	})
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		reqCount.Add(1)
		if r.URL.Path != "/" {
			w.WriteHeader(404)
			return
		}
		w.Header().Set("Content-Type", "text/html; charset=utf-8")
		_, _ = w.Write([]byte("<!doctype html><html><head><title>AetherScope Go</title></head><body><h1>AetherScope Go</h1></body></html>"))
	})

	ln, err := net.Listen("tcp", fmt.Sprintf("127.0.0.1:%d", *port))
	if err != nil {
		os.Exit(1)
	}
	fmt.Printf("AetherScope-Go ready at http://127.0.0.1:%d\n", *port)
	_ = http.Serve(ln, mux)
}
