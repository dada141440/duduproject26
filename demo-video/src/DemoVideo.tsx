import {
  AbsoluteFill,
  Audio,
  Easing,
  Img,
  Interactive,
  Sequence,
  Track,
  interpolate,
  staticFile,
  useCurrentFrame,
} from "remotion";

const Background: React.FC = () => (
  <AbsoluteFill
    style={{
      background:
        "radial-gradient(ellipse at 86% 20%, rgba(0,242,234,0.12), transparent 34%), radial-gradient(ellipse at 7% 86%, rgba(254,44,85,0.12), transparent 32%), linear-gradient(128deg, #080d15 0%, #101a27 53%, #080d14 100%)",
      fontFamily: '"Segoe UI", Arial, sans-serif',
      color: "#f7f9fc",
      overflow: "hidden",
    }}
  >
    <div
      style={{
        position: "absolute",
        inset: 34,
        border: "1px solid rgba(255,255,255,0.055)",
        borderRadius: 28,
      }}
    />
    <div
      style={{
        position: "absolute",
        left: 80,
        top: 105,
        width: 10,
        height: 10,
        borderRadius: 5,
        background: "#00f2ea",
        boxShadow: "0 0 24px rgba(0,242,234,0.8)",
      }}
    />
  </AbsoluteFill>
);

const ScreenshotFrame: React.FC<{
  src: string;
  name: string;
  frame: number;
}> = ({ src, name, frame }) => (
  <div
    style={{
      position: "absolute",
      left: 785,
      top: 196,
      width: 1040,
      height: 648,
      padding: 10,
      borderRadius: 23,
      background:
        "linear-gradient(140deg, rgba(0,242,234,0.35), rgba(255,255,255,0.08) 45%, rgba(254,44,85,0.28))",
      boxShadow: "0 34px 100px rgba(0,0,0,0.45)",
      opacity: interpolate(frame, [0, 20], [0, 1], {
        extrapolateLeft: "clamp",
        extrapolateRight: "clamp",
      }),
      translate: interpolate(frame, [0, 22], ["40px 0px", "0px 0px"], {
        easing: Easing.out(Easing.cubic),
        extrapolateLeft: "clamp",
        extrapolateRight: "clamp",
      }),
    }}
  >
    <Img
      name={name}
      src={staticFile(src)}
      style={{
        display: "block",
        width: "100%",
        height: "100%",
        borderRadius: 15,
        objectFit: "cover",
      }}
    />
  </div>
);

const StepPill: React.FC<{ children: string }> = ({ children }) => (
  <Interactive.Div
    name="Section label"
    style={{
      position: "absolute",
      left: 112,
      top: 136,
      height: 42,
      display: "flex",
      alignItems: "center",
      padding: "0 16px",
      border: "1px solid rgba(0,242,234,0.34)",
      borderRadius: 21,
      background: "rgba(0,242,234,0.08)",
      color: "#8dfaf4",
      fontSize: 20,
      fontWeight: 700,
      letterSpacing: 1.5,
    }}
  >
    {children}
  </Interactive.Div>
);

const AnimatedCursor: React.FC<{
  fromX: number;
  fromY: number;
  x: number;
  y: number;
  startFrame: number;
  clickFrame: number;
  label: string;
}> = ({ fromX, fromY, x, y, startFrame, clickFrame, label }) => {
  const frame = useCurrentFrame();
  const cursorX = interpolate(frame, [startFrame, clickFrame - 12], [fromX, x], {
    easing: Easing.out(Easing.cubic),
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const cursorY = interpolate(frame, [startFrame, clickFrame - 12], [fromY, y], {
    easing: Easing.out(Easing.cubic),
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const cursorScale = interpolate(
    frame,
    [clickFrame - 3, clickFrame, clickFrame + 8],
    [1, 0.82, 1],
    {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
    },
  );
  const ringOpacity = interpolate(
    frame,
    [clickFrame, clickFrame + 5, clickFrame + 20],
    [0, 0.9, 0],
    {
      extrapolateLeft: "clamp",
      extrapolateRight: "clamp",
    },
  );

  return (
    <>
      <div
        style={{
          position: "absolute",
          left: x - 28,
          top: y - 28,
          width: 56,
          height: 56,
          border: "3px solid #00f2ea",
          borderRadius: 28,
          opacity: ringOpacity,
          scale: interpolate(frame, [clickFrame, clickFrame + 20], [0.25, 1.7], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      />
      <div
        style={{
          position: "absolute",
          left: 0,
          top: 0,
          translate: `${cursorX}px ${cursorY}px`,
          scale: cursorScale,
          filter: "drop-shadow(0 8px 12px rgba(0,0,0,0.55))",
          zIndex: 20,
          pointerEvents: "none",
        }}
      >
        <svg width="44" height="52" viewBox="0 0 44 52" aria-hidden="true">
          <path
            d="M4 2L38 29L22 33L14 48Z"
            fill="#f7f9fc"
            stroke="#101722"
            strokeWidth="3"
            strokeLinejoin="round"
          />
        </svg>
        <div
          style={{
            position: "absolute",
            left: 34,
            top: 30,
            whiteSpace: "nowrap",
            padding: "7px 11px",
            borderRadius: 8,
            background: "#101722",
            border: "1px solid rgba(0,242,234,0.45)",
            color: "#eafdfb",
            fontSize: 16,
            fontWeight: 700,
            boxShadow: "0 10px 24px rgba(0,0,0,0.35)",
            opacity: interpolate(frame, [startFrame + 4, startFrame + 12], [0, 1], {
              extrapolateLeft: "clamp",
              extrapolateRight: "clamp",
            }),
          }}
        >
          {label}
        </div>
      </div>
    </>
  );
};

const Footer: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <>
      <Interactive.Div
        name="Footer brand"
        style={{
          position: "absolute",
          left: 112,
          bottom: 76,
          color: "rgba(230,239,249,0.7)",
          fontSize: 20,
          fontWeight: 600,
          letterSpacing: 1.2,
        }}
      >
        TIKTOK RUST LITE
      </Interactive.Div>
      <Interactive.Div
        name="Footer format"
        style={{
          position: "absolute",
          right: 112,
          bottom: 76,
          color: "rgba(230,239,249,0.55)",
          fontSize: 18,
          letterSpacing: 1,
        }}
      >
        PANDUAN CEPAT · V1.6.11
      </Interactive.Div>
      <div
        style={{
          position: "absolute",
          left: 112,
          right: 112,
          bottom: 48,
          height: 3,
          overflow: "hidden",
          borderRadius: 2,
          background: "rgba(255,255,255,0.12)",
        }}
      >
        <div
          style={{
            width: `${(frame / 2159) * 100}%`,
            height: "100%",
            background: "linear-gradient(90deg, #00f2ea, #fe2c55)",
          }}
        />
      </div>
    </>
  );
};

const Intro: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <Img
        name="TikTok Rust Lite logo"
        src={staticFile("brand/logo.png")}
        style={{
          position: "absolute",
          left: 116,
          top: 245,
          width: 132,
          height: 132,
          borderRadius: 24,
          objectFit: "cover",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          scale: interpolate(frame, [0, 22], [0.88, 1], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      />
      <Interactive.Div
        name="Opening title"
        style={{
          position: "absolute",
          left: 112,
          top: 420,
          width: 850,
          color: "#ffffff",
          fontSize: 82,
          fontWeight: 750,
          lineHeight: 1.08,
          letterSpacing: -2.5,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [4, 24], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [4, 26], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        LIVE lebih rapi.
        {"\n"}Produksi lebih ringan.
      </Interactive.Div>
      <Interactive.Div
        name="Opening subtitle"
        style={{
          position: "absolute",
          left: 118,
          top: 642,
          width: 650,
          color: "#b9c5d3",
          fontSize: 36,
          lineHeight: 1.35,
          opacity: interpolate(frame, [12, 32], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Kenalan dengan fitur utama dan alur mulai siaran.
      </Interactive.Div>
      <div
        style={{
          position: "absolute",
          right: 112,
          top: 238,
          width: 742,
          height: 500,
          borderRadius: 28,
          border: "1px solid rgba(255,255,255,0.13)",
          background:
            "linear-gradient(145deg, rgba(0,242,234,0.12), rgba(17,26,38,0.92) 58%, rgba(254,44,85,0.12))",
          boxShadow: "0 45px 100px rgba(0,0,0,0.36)",
        }}
      />
      <Img
        name="Opening workspace preview"
        src={staticFile("screenshots/workspace-live-feed.png")}
        style={{
          position: "absolute",
          right: 135,
          top: 288,
          width: 696,
          height: 402,
          borderRadius: 16,
          objectFit: "cover",
          opacity: interpolate(frame, [0, 22], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 22], ["22px 0px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      />
      <Interactive.Div
        name="Opening version badge"
        style={{
          position: "absolute",
          right: 146,
          bottom: 196,
          padding: "13px 20px",
          borderRadius: 18,
          background: "#121e2b",
          border: "1px solid rgba(0,242,234,0.28)",
          color: "#e5f7f6",
          fontSize: 22,
          fontWeight: 650,
        }}
      >
        TikTok Rust Lite · v1.6.11
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const Login: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>01 · SIAPKAN SIARAN</StepPill>
      <Interactive.Div
        name="Login scene title"
        style={{
          position: "absolute",
          left: 112,
          top: 248,
          width: 610,
          color: "#ffffff",
          fontSize: 84,
          fontWeight: 750,
          lineHeight: 1.08,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Masuk, lalu
        {"\n"}atur LIVE.
      </Interactive.Div>
      <Interactive.Div
        name="Login scene explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 442,
          width: 560,
          color: "#bcc9d8",
          fontSize: 38,
          lineHeight: 1.35,
        }}
      >
        Login lewat QR, browser resmi, atau import sesi.
      </Interactive.Div>
      <Interactive.Div
        name="Broadcast setup steps"
        style={{
          position: "absolute",
          left: 122,
          top: 566,
          width: 570,
          color: "#e9f2f7",
          fontSize: 30,
          lineHeight: 1.55,
          whiteSpace: "pre-line",
        }}
      >
        {"01  "}Isi judul dan kategori
        {"\n"}{"02  "}Pilih game bila relevan
        {"\n"}{"03  "}Tentukan format landscape / portrait
      </Interactive.Div>
      <ScreenshotFrame
        name="Atur judul dan kategori LIVE"
        src="screenshots/manage-broadcast.png"
        frame={frame}
      />
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={1180}
        y={390}
        startFrame={40}
        clickFrame={88}
        label="Pilih kategori"
      />
      <AnimatedCursor
        fromX={1180}
        fromY={390}
        x={1510}
        y={760}
        startFrame={100}
        clickFrame={170}
        label="Simpan"
      />
      <Interactive.Div
        name="Login scene screenshot caption"
        style={{
          position: "absolute",
          right: 122,
          top: 864,
          color: "#9bacbd",
          fontSize: 20,
        }}
      >
        Siapkan judul, kategori, dan detail siaran sebelum mulai.
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const Scenes: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>02 · SUSUN WORKSPACE</StepPill>
      <Interactive.Div
        name="Scenes title"
        style={{
          position: "absolute",
          left: 112,
          top: 244,
          width: 620,
          color: "#ffffff",
          fontSize: 84,
          fontWeight: 750,
          lineHeight: 1.1,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Rangkai scene
        {"\n"}sesuai gayamu.
      </Interactive.Div>
      <Interactive.Div
        name="Scenes explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 446,
          width: 565,
          color: "#bcc9d8",
          fontSize: 38,
          lineHeight: 1.35,
        }}
      >
        Tambahkan sumber, lalu atur komposisi di canvas.
      </Interactive.Div>
      <Interactive.Div
        name="Scene workflow"
        style={{
          position: "absolute",
          left: 122,
          top: 560,
          width: 555,
          color: "#e9f2f7",
          fontSize: 30,
          lineHeight: 1.52,
          whiteSpace: "pre-line",
        }}
      >
        {"01  "}Buat scene untuk tiap kebutuhan
        {"\n"}{"02  "}Tambah kamera, game, browser, atau media
        {"\n"}{"03  "}Drag untuk mengatur posisi dan ukuran
      </Interactive.Div>
      <ScreenshotFrame
        name="Workspace scene, sources, dan live feed"
        src="screenshots/workspace-live-feed.png"
        frame={frame}
      />
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={920}
        y={665}
        startFrame={35}
        clickFrame={95}
        label="Tambah source"
      />
      <AnimatedCursor
        fromX={920}
        fromY={665}
        x={1270}
        y={520}
        startFrame={145}
        clickFrame={210}
        label="Atur canvas"
      />
      <Interactive.Div
        name="Scenes canvas tip"
        style={{
          position: "absolute",
          right: 122,
          top: 864,
          color: "#9bacbd",
          fontSize: 20,
        }}
      >
        Shift + drag untuk stretch · Alt + drag untuk crop
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const Controls: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>03 · KONTROL SESUAI KEBIASAAN</StepPill>
      <Interactive.Div
        name="Controls title"
        style={{
          position: "absolute",
          left: 112,
          top: 244,
          width: 600,
          color: "#ffffff",
          fontSize: 84,
          fontWeight: 750,
          lineHeight: 1.1,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Atur audio
        {"\n"}dan shortcut.
      </Interactive.Div>
      <Interactive.Div
        name="Controls explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 445,
          width: 575,
          color: "#bcc9d8",
          fontSize: 38,
          lineHeight: 1.35,
        }}
      >
        Sesuaikan workflow sebelum tampil ke penonton.
      </Interactive.Div>
      <Interactive.Div
        name="Controls workflow"
        style={{
          position: "absolute",
          left: 122,
          top: 560,
          width: 550,
          color: "#e9f2f7",
          fontSize: 30,
          lineHeight: 1.52,
          whiteSpace: "pre-line",
        }}
      >
        {"01  "}Cek level Mic/Aux dan Desktop Audio
        {"\n"}{"02  "}Pilih transisi scene
        {"\n"}{"03  "}Atur hotkey di Settings
      </Interactive.Div>
      <ScreenshotFrame
        name="Pengaturan hotkey"
        src="screenshots/settings-hotkeys.png"
        frame={frame}
      />
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={1270}
        y={430}
        startFrame={40}
        clickFrame={105}
        label="Mic / desktop audio"
      />
      <AnimatedCursor
        fromX={1270}
        fromY={430}
        x={1480}
        y={700}
        startFrame={145}
        clickFrame={220}
        label="Hotkey F9"
      />
      <Interactive.Div
        name="Hotkey note"
        style={{
          position: "absolute",
          right: 122,
          top: 864,
          color: "#9bacbd",
          fontSize: 20,
        }}
      >
        Contoh default: F9 untuk mulai / berhenti streaming.
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const LiveFeed: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>04 · PANTAU INTERAKSI</StepPill>
      <Interactive.Div
        name="Live Feed title"
        style={{
          position: "absolute",
          left: 112,
          top: 244,
          width: 600,
          color: "#ffffff",
          fontSize: 84,
          fontWeight: 750,
          lineHeight: 1.1,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Jangan lewatkan
        {"\n"}momen LIVE.
      </Interactive.Div>
      <Interactive.Div
        name="Live Feed explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 445,
          width: 560,
          color: "#bcc9d8",
          fontSize: 38,
          lineHeight: 1.35,
        }}
      >
        Live Feed merangkum aktivitas penonton di satu panel.
      </Interactive.Div>
      <Interactive.Div
        name="Live Feed features"
        style={{
          position: "absolute",
          left: 122,
          top: 560,
          width: 550,
          color: "#e9f2f7",
          fontSize: 30,
          lineHeight: 1.52,
          whiteSpace: "pre-line",
        }}
      >
        {"01  "}Baca komentar dan chat
        {"\n"}{"02  "}Pantau Gift, follow, share, dan like
        {"\n"}{"03  "}Filter event atau pop out panel
      </Interactive.Div>
      <ScreenshotFrame
        name="Filter dan tampilan Live Feed"
        src="screenshots/live-feed-settings.png"
        frame={frame}
      />
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={1540}
        y={270}
        startFrame={38}
        clickFrame={96}
        label="Filter"
      />
      <AnimatedCursor
        fromX={1540}
        fromY={270}
        x={1390}
        y={760}
        startFrame={145}
        clickFrame={215}
        label="Pop out"
      />
      <Interactive.Div
        name="Live Feed note"
        style={{
          position: "absolute",
          right: 122,
          top: 864,
          color: "#9bacbd",
          fontSize: 20,
        }}
      >
        Atur filter dan tampilan dari ikon Settings pada Live Feed.
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const OnAir: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>05 · TAYANG & REKAM</StepPill>
      <Interactive.Div
        name="On Air title"
        style={{
          position: "absolute",
          left: 112,
          top: 244,
          width: 650,
          color: "#ffffff",
          fontSize: 84,
          fontWeight: 750,
          lineHeight: 1.1,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Go LIVE dengan
        {"\n"}kontrol jelas.
      </Interactive.Div>
      <Interactive.Div
        name="On Air explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 445,
          width: 560,
          color: "#bcc9d8",
          fontSize: 38,
          lineHeight: 1.35,
        }}
      >
        Pastikan scene dan audio siap, lalu mulai siaran.
      </Interactive.Div>
      <Interactive.Div
        name="On Air workflow"
        style={{
          position: "absolute",
          left: 122,
          top: 560,
          width: 550,
          color: "#e9f2f7",
          fontSize: 30,
          lineHeight: 1.52,
          whiteSpace: "pre-line",
        }}
      >
        {"01  "}Klik Go Live dan konfirmasi detail
        {"\n"}{"02  "}Pantau status serta Live Feed
        {"\n"}{"03  "}Klik Start Recording bila perlu
      </Interactive.Div>
      <ScreenshotFrame
        name="Kontrol siaran dan Live Feed"
        src="screenshots/workspace-live-feed.png"
        frame={frame}
      />
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={1480}
        y={760}
        startFrame={35}
        clickFrame={105}
        label="Go Live"
      />
      <AnimatedCursor
        fromX={1480}
        fromY={760}
        x={1280}
        y={670}
        startFrame={150}
        clickFrame={220}
        label="Mulai rekaman"
      />
      <Interactive.Div
        name="On Air safety note"
        style={{
          position: "absolute",
          right: 122,
          top: 864,
          color: "#9bacbd",
          fontSize: 20,
        }}
      >
        Gunakan Preview dan Transition bila Studio Mode aktif.
      </Interactive.Div>
    </AbsoluteFill>
  );
};

const WrapUp: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <StepPill>SELESAI SIARAN</StepPill>
      <Interactive.Div
        name="Wrap-up title"
        style={{
          position: "absolute",
          left: 112,
          top: 248,
          width: 790,
          color: "#ffffff",
          fontSize: 76,
          fontWeight: 750,
          lineHeight: 1.1,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 18], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 20], ["0px 24px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Tinjau hasil LIVE.
        {"\n"}Siapkan LIVE lagi.
      </Interactive.Div>
      <Interactive.Div
        name="Wrap-up explanation"
        style={{
          position: "absolute",
          left: 118,
          top: 450,
          width: 630,
          color: "#bcc9d8",
          fontSize: 36,
          lineHeight: 1.4,
        }}
      >
        LIVE Summary menyimpan metrik siaran dan transkrip chat secara lokal.
      </Interactive.Div>
      <Interactive.Div
        name="Wrap-up report contents"
        style={{
          position: "absolute",
          left: 122,
          top: 600,
          width: 600,
          color: "#e9f2f7",
          fontSize: 29,
          lineHeight: 1.55,
          whiteSpace: "pre-line",
        }}
      >
        Durasi · penonton · likes · Gift
        {"\n"}Ringkasan aktivitas dan chat
        {"\n"}Tersimpan di perangkat, tidak diunggah otomatis
      </Interactive.Div>
      <div
        style={{
          position: "absolute",
          right: 122,
          top: 254,
          width: 790,
          height: 500,
          padding: 34,
          border: "1px solid rgba(0,242,234,0.22)",
          borderRadius: 26,
          background: "linear-gradient(145deg, rgba(19,31,45,0.96), rgba(11,17,26,0.97))",
          boxShadow: "0 34px 90px rgba(0,0,0,0.38)",
          opacity: interpolate(frame, [0, 22], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 22], ["32px 0px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        <Interactive.Div
          name="Summary card title"
          style={{
            color: "#f7f9fc",
            fontSize: 40,
            fontWeight: 700,
            marginBottom: 16,
          }}
        >
          LIVE Summary
        </Interactive.Div>
        <Interactive.Div
          name="Summary card subtitle"
          style={{
            color: "#95a8ba",
            fontSize: 23,
            marginBottom: 34,
          }}
        >
          Ringkasan broadcast kamu
        </Interactive.Div>
        <div style={{ display: "flex", gap: 16, marginBottom: 18 }}>
          <div
            style={{
              flex: 1,
              height: 126,
              padding: 19,
              borderRadius: 16,
              background: "rgba(255,255,255,0.045)",
              border: "1px solid rgba(255,255,255,0.08)",
            }}
          >
            <Interactive.Div
              name="Summary metric label one"
              style={{ color: "#9bacbd", fontSize: 19, marginBottom: 16 }}
            >
              PENONTON
            </Interactive.Div>
            <Interactive.Div
              name="Summary metric value one"
              style={{ color: "#00f2ea", fontSize: 27, fontWeight: 700 }}
            >
              Statistik siaran
            </Interactive.Div>
          </div>
          <div
            style={{
              flex: 1,
              height: 126,
              padding: 19,
              borderRadius: 16,
              background: "rgba(255,255,255,0.045)",
              border: "1px solid rgba(255,255,255,0.08)",
            }}
          >
            <Interactive.Div
              name="Summary metric label two"
              style={{ color: "#9bacbd", fontSize: 19, marginBottom: 16 }}
            >
              INTERAKSI
            </Interactive.Div>
            <Interactive.Div
              name="Summary metric value two"
              style={{ color: "#fe6682", fontSize: 27, fontWeight: 700 }}
            >
              Chat & aktivitas
            </Interactive.Div>
          </div>
        </div>
        <div
          style={{
            height: 110,
            padding: 19,
            borderRadius: 16,
            background: "rgba(0,242,234,0.055)",
            border: "1px solid rgba(0,242,234,0.14)",
          }}
        >
          <Interactive.Div
            name="Summary transcript label"
            style={{ color: "#9bacbd", fontSize: 19, marginBottom: 14 }}
          >
            TRANSKRIP CHAT
          </Interactive.Div>
          <Interactive.Div
            name="Summary transcript copy"
            style={{ color: "#e5edf5", fontSize: 24 }}
          >
            Cari kembali momen penting setelah LIVE.
          </Interactive.Div>
        </div>
      </div>
      <AnimatedCursor
        fromX={720}
        fromY={700}
        x={1270}
        y={390}
        startFrame={35}
        clickFrame={95}
        label="Buka ringkasan"
      />
      <AnimatedCursor
        fromX={1270}
        fromY={390}
        x={1480}
        y={650}
        startFrame={145}
        clickFrame={210}
        label="Cari chat"
      />
    </AbsoluteFill>
  );
};

const EndCard: React.FC = () => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill>
      <Background />
      <Img
        name="Closing brand logo"
        src={staticFile("brand/logo.png")}
        style={{
          position: "absolute",
          left: 190,
          top: 294,
          width: 220,
          height: 220,
          borderRadius: 38,
          objectFit: "cover",
          opacity: interpolate(frame, [0, 20], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      />
      <Interactive.Div
        name="Closing title"
        style={{
          position: "absolute",
          left: 470,
          top: 314,
          width: 1180,
          color: "#ffffff",
          fontSize: 82,
          fontWeight: 750,
          lineHeight: 1.13,
          letterSpacing: -2,
          whiteSpace: "pre-line",
          opacity: interpolate(frame, [0, 22], [0, 1], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
          translate: interpolate(frame, [0, 24], ["0px 22px", "0px 0px"], {
            easing: Easing.out(Easing.cubic),
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          }),
        }}
      >
        Siapkan scene.
        {"\n"}Cek audio. Tayang.
      </Interactive.Div>
      <Interactive.Div
        name="Closing product name"
        style={{
          position: "absolute",
          left: 478,
          top: 520,
          color: "#9df8f3",
          fontSize: 36,
          fontWeight: 650,
          letterSpacing: 1,
        }}
      >
        TikTok Rust Lite · v1.6.11
      </Interactive.Div>
      <Interactive.Div
        name="Closing call to action"
        style={{
          position: "absolute",
          left: 478,
          top: 618,
          color: "#c5d0dc",
          fontSize: 31,
          lineHeight: 1.4,
        }}
      >
        Coba alur sederhana ini untuk LIVE berikutnya.
      </Interactive.Div>
      <Interactive.Div
        name="Independence notice"
        style={{
          position: "absolute",
          left: 478,
          top: 754,
          color: "rgba(201,213,225,0.6)",
          fontSize: 19,
        }}
      >
        Proyek independen, tidak berafiliasi dengan TikTok.
      </Interactive.Div>
    </AbsoluteFill>
  );
};

export const DemoVideo: React.FC = () => (
  <AbsoluteFill
    style={{
      fontFamily: '"Segoe UI", Arial, sans-serif',
      color: "#f7f9fc",
    }}
  >
    <Track name="Demo scenes">
      <Sequence name="Opening" durationInFrames={150}>
        <Intro />
      </Sequence>
      <Sequence name="Login and setup" from={150} durationInFrames={300}>
        <Login />
      </Sequence>
      <Sequence name="Scenes and sources" from={450} durationInFrames={390}>
        <Scenes />
      </Sequence>
      <Sequence name="Audio and hotkeys" from={840} durationInFrames={300}>
        <Controls />
      </Sequence>
      <Sequence name="Live Feed" from={1140} durationInFrames={300}>
        <LiveFeed />
      </Sequence>
      <Sequence name="Go LIVE and record" from={1440} durationInFrames={300}>
        <OnAir />
      </Sequence>
      <Sequence name="LIVE Summary" from={1740} durationInFrames={270}>
        <WrapUp />
      </Sequence>
      <Sequence name="Closing" from={2010} durationInFrames={150}>
        <EndCard />
      </Sequence>
    </Track>
    <Track name="UI click sounds">
      <Sequence name="Choose category click" from={238} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Save setup click" from={320} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Add source click" from={545} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Arrange canvas click" from={660} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Audio settings click" from={945} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Hotkey click" from={1060} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Live Feed filter click" from={1236} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Live Feed popout click" from={1355} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Go Live click" from={1545} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Start recording click" from={1660} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Open summary click" from={1835} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
      <Sequence name="Search chat click" from={1950} durationInFrames={5}>
        <Audio src={staticFile("audio/click.wav")} volume={0.28} />
      </Sequence>
    </Track>
    <Audio
      name="Indonesian voiceover"
      src={staticFile("audio/voiceover-id.mp3")}
      volume={0.9}
    />
    <Footer />
  </AbsoluteFill>
);
