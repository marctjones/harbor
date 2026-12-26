# Harbor v0.2.0 Roadmap

**Vision:** Security-first, Rust-based desktop application framework for local-first web apps

**Goal:** Replace subprocess Servo with an embedded engine, enforce a deny of TCP, UDP, and IP, and deliver a native app experience. Unix sockets and named pipes both fit Harbor’s transport rule.

**Timeline:** The January–March 2026 dates below are historical. Current status lives in `IMPLEMENTATION_PLAN.md`.

---

## 📊 Visual Timeline (Gantt Chart)

```mermaid
gantt
    title Harbor v0.2.0 Implementation Timeline
    dateFormat YYYY-MM-DD
    section Phase 1: Servo Patches
    Create connector patch         :p1-1, 2026-01-28, 5d
    Test URL parsing              :p1-2, after p1-1, 3d
    Verify Servo builds           :p1-3, after p1-2, 2d

    section Phase 2: Servoshell
    Fork servoshell code          :p2-1, after p1-3, 7d
    Strip browser chrome          :p2-2, after p2-1, 5d
    Verify compilation            :p2-3, after p2-2, 3d

    section Phase 3: Connector
    Implement routing             :p3-1, after p1-3, 5d
    Add Unix socket support       :p3-2, after p3-1, 3d
    Transport inheritance         :p3-3, after p3-2, 4d
    Test blocking                 :p3-4, after p3-3, 3d

    section Phase 4: Window & Events
    Create window (winit)         :p4-1, after p2-3, 3d
    GPU surface (surfman)         :p4-2, after p4-1, 4d
    Event loop integration        :p4-3, after p4-2, 5d
    Event callbacks               :p4-4, after p4-3, 3d

    section Phase 5: Integration
    Connect Harbor to Rigging     :p5-1, after p4-4, 3d
    External link detection       :p5-2, after p5-1, 2d
    End-to-end testing           :p5-3, after p5-2, 4d

    section Phase 6: Polish
    Error handling                :p6-1, after p5-3, 3d
    Performance benchmarks        :p6-2, after p6-1, 2d
    Examples & docs               :p6-3, after p6-2, 3d
    Release prep                  :p6-4, after p6-3, 2d
```

---

## 🎯 Milestones

### [Phase 1: Servo Patches & Setup](https://github.com/marctjones/harbor/milestone/1)
**Duration:** 1-2 weeks (Jan 28 - Feb 11)
**Goal:** Create and test Servo patches for connector injection

**Issues (3):**
- [#48](https://github.com/marctjones/harbor/issues/48) Create connector injection patch for Servo
- [#40](https://github.com/marctjones/harbor/issues/40) Implement native parsing for http::unix:// URL format
- [#39](https://github.com/marctjones/harbor/issues/39) Extend ServoUrl structure with TransportInfo enum

**Success Criteria:**
- ✅ Patches apply cleanly to upstream Servo
- ✅ Servo compiles with patches
- ✅ ServoBuilder::with_connector() method exists

---

### [Phase 2: Servoshell Integration](https://github.com/marctjones/harbor/milestone/2)
**Duration:** 2-3 weeks (Feb 4 - Feb 25)
**Dependencies:** Phase 1
**Goal:** Fork servoshell embedding code into Rigging, strip browser chrome

**Issues (2):**
- [#45](https://github.com/marctjones/harbor/issues/45) **EPIC:** Servo Embedding - Replace subprocess with embedded engine
- [#2](https://github.com/marctjones/harbor/issues/2) Fork servoshell into Rigging

**Success Criteria:**
- ✅ Rigging compiles with `cargo build --features servo`
- ✅ No browser chrome (URL bar, tabs, bookmarks removed)
- Window opens. Painted page content is not confirmed on current `main`

---

### [Phase 3: Connector Injection](https://github.com/marctjones/harbor/milestone/3)
**Duration:** 1-2 weeks (Feb 11 - Feb 25)
**Dependencies:** Phase 1 & 2
**Goal:** Integrate the Unix connector with Servo, and enforce a deny of TCP, UDP, and IP

**Issues (5):**
- [#38](https://github.com/marctjones/harbor/issues/38) **EPIC:** Native transport-aware URL support
- [#44](https://github.com/marctjones/harbor/issues/44) Add Unix socket connection support in connector
- [#43](https://github.com/marctjones/harbor/issues/43) Extend connector to route based on transport type
- [#42](https://github.com/marctjones/harbor/issues/42) Add transport info bridge in http_loader.rs
- [#41](https://github.com/marctjones/harbor/issues/41) Implement relative URL resolution with transport inheritance

**Success Criteria:**
- Unix socket connections work
- TCP, UDP, and IP URLs are refused. Harbor currently calls `BrowserConfig::unix_only()`. **`unix_only()` is not enforced yet**
- `http::unix:///tmp/app.sock/` URLs load correctly
- Named pipes remain a later Windows transport and fit the same deny rule

---

### [Phase 4: Window & Events](https://github.com/marctjones/harbor/milestone/4)
**Duration:** 1-2 weeks (Feb 18 - Mar 4)
**Dependencies:** Phase 2
**Goal:** Full window lifecycle and event handling

**Issues (4):**
- [#46](https://github.com/marctjones/harbor/issues/46) **EPIC:** Window Management & Event Loop Integration
- [#51](https://github.com/marctjones/harbor/issues/51) Integrate Servo event loop with winit
- [#50](https://github.com/marctjones/harbor/issues/50) Implement GPU surface management with surfman
- [#49](https://github.com/marctjones/harbor/issues/49) Implement window creation with winit

**Success Criteria:**
- ✅ Window opens with correct size/title
- ✅ Mouse/keyboard input works
- ✅ Resize updates Servo viewport
- ✅ Close button exits cleanly

---

### [Phase 5: Harbor Integration](https://github.com/marctjones/harbor/milestone/5)
**Duration:** 1 week (Feb 25 - Mar 4)
**Dependencies:** Phase 4
**Goal:** Connect Harbor CLI to Rigging, end-to-end testing

**Issues (3):**
- [#54](https://github.com/marctjones/harbor/issues/54) End-to-end integration testing
- [#53](https://github.com/marctjones/harbor/issues/53) Connect Harbor CLI to Rigging embedded Servo
- [#52](https://github.com/marctjones/harbor/issues/52) Implement external link detection and OS browser delegation

**Success Criteria:**
- `harbor --example hello-flask` shows the Flask page
- External links open in the system browser
- TCP, UDP, and IP URLs are refused by the engine
- Backend crash recovery works

Painted page content is not confirmed on current `main`. See `IMPLEMENTATION_PLAN.md` and `TROUBLESHOOTING.md`.

---

### [Phase 6: Polish & Production](https://github.com/marctjones/harbor/milestone/6)
**Duration:** 1 week (Mar 4 - Mar 11)
**Dependencies:** Phase 5
**Goal:** Production-ready release with docs and examples

**Issues (11):**
- [#47](https://github.com/marctjones/harbor/issues/47) **EPIC:** Production Polish, Examples & Documentation
- [#37](https://github.com/marctjones/harbor/issues/37) Document lessons learned and next steps
- [#36](https://github.com/marctjones/harbor/issues/36) Performance benchmarking and optimization
- [#11](https://github.com/marctjones/harbor/issues/11) Add Node.js example
- [#10](https://github.com/marctjones/harbor/issues/10) Add FastAPI example
- [#9](https://github.com/marctjones/harbor/issues/9) Configuration validation and path expansion
- [#8](https://github.com/marctjones/harbor/issues/8) Backend stdout/stderr capture and log forwarding
- [#6](https://github.com/marctjones/harbor/issues/6) Socket permission setting (0600)
- [#5](https://github.com/marctjones/harbor/issues/5) Signal handling (SIGINT, SIGTERM)
- [#4](https://github.com/marctjones/harbor/issues/4) PID file management for backend processes
- [#3](https://github.com/marctjones/harbor/issues/3) Detailed error messages and recovery suggestions

**Success Criteria:**
- Comprehensive error messages
- Performance benchmarks documented
- 3+ working examples (Flask, FastAPI, Node.js)
- Documentation complete
- v0.2.0 ready for release

---

## 🚀 Post-v0.2.0: Future Work

### [Future: TUI-to-GUI Rendering](https://github.com/marctjones/harbor/milestone/7) (23 issues)
**Status:** Experimental, not part of core Harbor vision
**Epic:** [#12](https://github.com/marctjones/harbor/issues/12) Harbor as Universal TUI-to-GUI Renderer

This explores rendering TUI applications (Textual, Rich, Cursive) as GUI apps. May be explored after v0.2.0 if there's community interest.

---

## 📈 Progress Tracking

**GitHub Projects Board:** https://github.com/users/marctjones/projects/19

### Critical Path
```
Phase 1 → Phase 2 → Phase 3 → Phase 4 → Phase 5 → Phase 6 → v0.2.0 Release
```

### Blockers
- Phase 2, 3, 4, 5, 6 blocked until Phase 1 complete
- Phase 4, 5, 6 blocked until Phase 2 complete
- Phase 5, 6 blocked until Phase 4 complete
- v0.2.0 blocked until Phase 6 complete

### Key Dependencies
```mermaid
graph TD
    P1[Phase 1: Servo Patches] --> P2[Phase 2: Servoshell]
    P1 --> P3[Phase 3: Connector]
    P2 --> P4[Phase 4: Window & Events]
    P3 --> P5[Phase 5: Integration]
    P4 --> P5
    P5 --> P6[Phase 6: Polish]
    P6 --> V02[v0.2.0 Release]
```

---

## 🎯 Vision Alignment

| Vision Pillar | Implementation | Status |
|---------------|----------------|--------|
| **Security by Architecture** | Engine refuses TCP, UDP, and IP. Unix sockets and named pipes stay allowed (Phase 3) | Not enforced yet. `unix_only()` is requested and ignored |
| **Developer Freedom** | Any backend framework (Flask/Node/etc) | Working |
| **Performance & Efficiency** | Embedded Servo, benchmarks (Phase 6) | Planned |
| **Open Web & Servo** | Full Servo integration (Phase 2) | Planned |
| **Local-First Philosophy** | External links → OS browser (Phase 5) | Planned |

---

## 📊 Issue Statistics

- **Total Issues:** 51 (excluding TUI experimental work)
- **Epics:** 5 (4 core + 1 experimental)
- **Critical Issues:** 4
- **High Priority:** 15
- **Medium Priority:** 22
- **Low Priority:** 10

### By Component
- `servo-integration`: 18 issues
- `backend`: 8 issues
- `config`: 2 issues
- `documentation`: 5 issues

### By Effort
- **Small:** 12 issues (1-2 days each)
- **Medium:** 21 issues (3-5 days each)
- **Large:** 8 issues (1-2 weeks each)

---

## 🏁 Release Criteria

### v0.2.0 Must Have
- [ ] Flask example works end-to-end with a painted page
- [ ] Embedded Servo, with painted content confirmed
- [ ] Deny of TCP, UDP, and IP enforced. Unix sockets now; named pipes later. `unix_only()` is not enforced yet
- [ ] External links open in browser
- [ ] Window management working
- [ ] Error messages helpful
- [ ] Performance benchmarked
- [ ] Documentation complete

### v0.2.0 Nice to Have
- [ ] FastAPI example
- [ ] Node.js example
- [ ] Windows support (Named Pipes)
- [ ] macOS testing

---

## 📝 Next Steps

Use `IMPLEMENTATION_PLAN.md` for the current remaining work. The open product items include:

1. Confirm painted Flask content in the Harbor window
2. Enforce the deny of TCP, UDP, and IP. `unix_only()` is not enforced yet
3. External link delegation to the OS browser
4. Named pipes on Windows, which fit the same transport rule
5. Packaging, extra examples, and documentation

---

**Last Updated:** December 25, 2026. Design claims follow the Harbor transport rule. For current implementation status, treat `IMPLEMENTATION_PLAN.md` as the source.
**Project Board:** https://github.com/users/marctjones/projects/19
**Milestones:** https://github.com/marctjones/harbor/milestones
