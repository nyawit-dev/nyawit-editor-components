//! Animasi dan gerakan bawaan komponen: easing, durasi token,
//! ripple/state-layer, dan indikator tak tentu yang meminta redraw
//! sendiri tanpa tick dari host.
//!
//! Prinsipnya:
//!
//! - Semua animasi berbasis waktu dinding ([`Instant`]), bukan jumlah
//!   frame, jadi kecepatannya sama di layar 60 Hz maupun 144 Hz.
//! - Komponen yang sedang beranimasi meminta frame berikutnya lewat
//!   `canvas::Action::request_redraw`; begitu diam/selesai ia berhenti
//!   meminta, jadi aplikasi yang diam tidak menggambar ulang.
//! - [`Theme::reduced_motion`] atau saklar global
//!   [`set_reduced_motion_global`] mematikan animasi non-esensial:
//!   transisi langsung ke nilai akhir, ripple tidak digambar, dan
//!   indikator tak tentu tampil statis tanpa meminta redraw.
//!
//! Kode di modul ini original clean-room; kurva easing dan token
//! durasi mengikuti nilai baku spesifikasi Material (angka token,
//! bukan kode).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Element, Length, Point, Rectangle, Size};
use nyawit_editor_theme::{Color, Theme};

use crate::native::{iced_color, ComponentEvent};

// ---------------------------------------------------------------------------
// Reduced motion
// ---------------------------------------------------------------------------

static REDUCED_MOTION_GLOBAL: AtomicBool = AtomicBool::new(false);

/// Atur saklar global gerakan dikurangi. Berlaku untuk semua tema;
/// tema juga bisa mengaturnya sendiri lewat
/// [`Theme::with_reduced_motion`]. Salah satu menyala saja cukup
/// untuk mematikan animasi.
pub fn set_reduced_motion_global(reduced: bool) {
    REDUCED_MOTION_GLOBAL.store(reduced, Ordering::Relaxed);
}

/// Nilai saklar global gerakan dikurangi saat ini.
pub fn reduced_motion_global() -> bool {
    REDUCED_MOTION_GLOBAL.load(Ordering::Relaxed)
}

/// Apakah animasi harus dimatikan untuk tema ini (tema atau global).
pub fn reduced_motion(theme: &Theme) -> bool {
    theme.reduced_motion || reduced_motion_global()
}

// ---------------------------------------------------------------------------
// Easing
// ---------------------------------------------------------------------------

/// Kurva easing baku Material, sebagai cubic-bezier CSS.
///
/// Nilai titik kontrolnya adalah token spesifikasi Material:
/// standard `(0.4, 0, 0.2, 1)`, decelerate `(0, 0, 0.2, 1)` untuk
/// elemen yang masuk, accelerate `(0.4, 0, 1, 1)` untuk elemen yang
/// keluar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    /// Lurus tanpa percepatan; untuk putaran indikator.
    Linear,
    /// Gerakan umum di dalam layar.
    #[default]
    Standard,
    /// Masuk layar: cepat di awal, melambat di akhir.
    Decelerate,
    /// Keluar layar: lambat di awal, cepat di akhir.
    Accelerate,
}

impl Easing {
    /// Titik kontrol cubic-bezier `(x1, y1, x2, y2)`, atau `None`
    /// untuk linear.
    pub const fn control_points(self) -> Option<(f32, f32, f32, f32)> {
        match self {
            Self::Linear => None,
            Self::Standard => Some((0.4, 0.0, 0.2, 1.0)),
            Self::Decelerate => Some((0.0, 0.0, 0.2, 1.0)),
            Self::Accelerate => Some((0.4, 0.0, 1.0, 1.0)),
        }
    }

    /// Nilai easing pada kemajuan `t` (0.0..=1.0, dijepit).
    /// `apply(0) == 0` dan `apply(1) == 1` untuk semua kurva.
    pub fn apply(self, t: f32) -> f32 {
        let t = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match self.control_points() {
            None => t,
            Some((x1, y1, x2, y2)) => cubic_bezier_y(x1, y1, x2, y2, t),
        }
    }
}

/// Satu sumbu kurva bezier kubik dengan ujung 0 dan 1.
fn bezier_axis(p1: f32, p2: f32, u: f32) -> f32 {
    let v = 1.0 - u;
    3.0 * v * v * u * p1 + 3.0 * v * u * u * p2 + u * u * u
}

/// Turunan [`bezier_axis`] terhadap `u`.
fn bezier_axis_derivative(p1: f32, p2: f32, u: f32) -> f32 {
    let v = 1.0 - u;
    3.0 * v * v * p1 + 6.0 * v * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

/// Selesaikan `y` cubic-bezier untuk `x = t`: cari parameter `u`
/// dengan Newton, jatuh ke bisection bila turunan terlalu datar
/// (mis. decelerate di dekat 0).
fn cubic_bezier_y(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let mut u = t;
    for _ in 0..8 {
        let error = bezier_axis(x1, x2, u) - t;
        if error.abs() < 1e-6 {
            return bezier_axis(y1, y2, u);
        }
        let derivative = bezier_axis_derivative(x1, x2, u);
        if derivative.abs() < 1e-6 {
            break;
        }
        u = (u - error / derivative).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..32 {
        u = (lo + hi) / 2.0;
        if bezier_axis(x1, x2, u) < t {
            lo = u;
        } else {
            hi = u;
        }
    }
    bezier_axis(y1, y2, u)
}

/// Interpolasi linear `from..to` sebesar `t` (dijepit 0.0..=1.0).
pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    from + (to - from) * t
}

/// Interpolasi warna tema sebesar `t`, termasuk kanal alfa.
pub fn lerp_color(from: Color, to: Color, t: f32) -> Color {
    let mix = |a: u8, b: u8| lerp(f32::from(a), f32::from(b), t).round() as u8;
    Color::rgba(
        mix(from.r, to.r),
        mix(from.g, to.g),
        mix(from.b, to.b),
        mix(from.a, to.a),
    )
}

// ---------------------------------------------------------------------------
// Token durasi
// ---------------------------------------------------------------------------

/// Token durasi Material dalam milidetik, dari yang tercepat.
pub mod duration {
    use std::time::Duration;

    /// 50 ms: perubahan sangat kecil (state layer).
    pub const SHORT_1: Duration = Duration::from_millis(50);
    /// 100 ms.
    pub const SHORT_2: Duration = Duration::from_millis(100);
    /// 150 ms.
    pub const SHORT_3: Duration = Duration::from_millis(150);
    /// 200 ms: transisi kecil bawaan.
    pub const SHORT_4: Duration = Duration::from_millis(200);
    /// 250 ms.
    pub const MEDIUM_1: Duration = Duration::from_millis(250);
    /// 300 ms: transisi permukaan bawaan.
    pub const MEDIUM_2: Duration = Duration::from_millis(300);
    /// 350 ms.
    pub const MEDIUM_3: Duration = Duration::from_millis(350);
    /// 400 ms.
    pub const MEDIUM_4: Duration = Duration::from_millis(400);
    /// 450 ms: ripple dan transisi besar.
    pub const LONG_1: Duration = Duration::from_millis(450);
    /// 500 ms.
    pub const LONG_2: Duration = Duration::from_millis(500);
    /// 550 ms.
    pub const LONG_3: Duration = Duration::from_millis(550);
    /// 600 ms.
    pub const LONG_4: Duration = Duration::from_millis(600);
    /// 700 ms.
    pub const EXTRA_LONG_1: Duration = Duration::from_millis(700);
    /// 800 ms.
    pub const EXTRA_LONG_2: Duration = Duration::from_millis(800);
    /// 900 ms.
    pub const EXTRA_LONG_3: Duration = Duration::from_millis(900);
    /// 1000 ms: satu putaran indikator tak tentu.
    pub const EXTRA_LONG_4: Duration = Duration::from_millis(1000);
}

// ---------------------------------------------------------------------------
// Tween: satu transisi nilai berbasis Instant
// ---------------------------------------------------------------------------

/// Satu transisi nilai `f32` dari `from` ke `to` selama `duration`
/// dengan easing tertentu, dievaluasi dari [`Instant`] — host tidak
/// perlu mengirim tick, cukup menggambar ulang selama
/// [`Tween::is_animating`] dan membaca [`Tween::value_at`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    duration: Duration,
    easing: Easing,
    reduced: bool,
}

impl Tween {
    /// Transisi baru mulai `start`. Bila `reduced` menyala atau
    /// durasi nol, nilainya langsung `to` dan tidak pernah
    /// beranimasi.
    pub fn new(
        from: f32,
        to: f32,
        start: Instant,
        duration: Duration,
        easing: Easing,
        reduced: bool,
    ) -> Self {
        Self {
            from,
            to,
            start,
            duration,
            easing,
            reduced,
        }
    }

    /// Transisi yang menghormati pengaturan reduced-motion tema.
    pub fn for_theme(
        theme: &Theme,
        from: f32,
        to: f32,
        start: Instant,
        duration: Duration,
        easing: Easing,
    ) -> Self {
        Self::new(from, to, start, duration, easing, reduced_motion(theme))
    }

    /// Transisi yang sudah selesai pada `value` (keadaan diam).
    pub fn settled(value: f32, at: Instant) -> Self {
        Self::new(value, value, at, Duration::ZERO, Easing::Linear, false)
    }

    /// Nilai tujuan transisi.
    pub fn target(&self) -> f32 {
        self.to
    }

    /// Kemajuan mentah 0.0..=1.0 pada `now` (sebelum easing).
    pub fn progress_at(&self, now: Instant) -> f32 {
        if self.reduced || self.duration.is_zero() {
            return 1.0;
        }
        let elapsed = now.saturating_duration_since(self.start);
        (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// Nilai tereasing pada `now`.
    pub fn value_at(&self, now: Instant) -> f32 {
        lerp(self.from, self.to, self.easing.apply(self.progress_at(now)))
    }

    /// Apakah transisi masih berjalan pada `now` (host perlu
    /// menggambar frame berikutnya).
    pub fn is_animating(&self, now: Instant) -> bool {
        self.progress_at(now) < 1.0
    }

    /// Mulai transisi baru menuju `to` dari nilai saat ini pada
    /// `now`, mempertahankan durasi/easing/reduced yang sama.
    /// Mengembalikan `false` bila tujuannya sama dan sudah diam,
    /// agar host tahu tidak ada frame baru yang perlu diminta.
    pub fn retarget(&mut self, to: f32, now: Instant) -> bool {
        if to == self.to && !self.is_animating(now) {
            return false;
        }
        self.from = self.value_at(now);
        self.to = to;
        self.start = now;
        true
    }

    /// Selesaikan transisi seketika pada nilai tujuannya.
    pub fn finish(&mut self) {
        self.from = self.to;
        self.duration = Duration::ZERO;
    }
}

// ---------------------------------------------------------------------------
// State layer
// ---------------------------------------------------------------------------

/// Keadaan interaksi permukaan untuk state layer Material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Interaction {
    /// Diam, tanpa lapisan keadaan.
    #[default]
    Enabled,
    /// Kursor di atas permukaan.
    Hover,
    /// Fokus keyboard.
    Focus,
    /// Sedang ditekan.
    Pressed,
    /// Sedang diseret.
    Dragged,
    /// Nonaktif; tanpa lapisan, warna konten diredupkan pemakai.
    Disabled,
}

impl Interaction {
    /// Opasitas state layer Material untuk keadaan ini
    /// (hover 8%, focus/pressed 10%, dragged 16%).
    pub const fn state_layer_alpha(self) -> f32 {
        match self {
            Self::Enabled | Self::Disabled => 0.0,
            Self::Hover => 0.08,
            Self::Focus | Self::Pressed => 0.10,
            Self::Dragged => 0.16,
        }
    }
}

/// Warna permukaan sesudah state layer: `content` dicampur di atas
/// `surface` sebesar opasitas keadaan. `alpha` hasil interpolasi
/// (mis. dari [`Tween`]) bisa diberikan langsung lewat
/// [`state_layer_color_with_alpha`].
pub fn state_layer_color(surface: Color, content: Color, interaction: Interaction) -> Color {
    state_layer_color_with_alpha(surface, content, interaction.state_layer_alpha())
}

/// Seperti [`state_layer_color`] dengan opasitas eksplisit, untuk
/// state layer yang dianimasikan antar-keadaan.
pub fn state_layer_color_with_alpha(surface: Color, content: Color, alpha: f32) -> Color {
    surface.blend(content, alpha)
}

/// State layer yang bertransisi halus antar-keadaan interaksi.
///
/// Host memanggil [`AnimatedStateLayer::set`] saat keadaan berubah
/// dan menggambar ulang selama [`AnimatedStateLayer::is_animating`];
/// di dalam canvas, [`AnimatedStateLayer::redraw_action`] memberi
/// aksi redraw yang tepat (atau `None` saat diam).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimatedStateLayer {
    interaction: Interaction,
    alpha: Tween,
}

impl AnimatedStateLayer {
    /// State layer diam pada `interaction`.
    pub fn new(interaction: Interaction, at: Instant) -> Self {
        Self {
            interaction,
            alpha: Tween::settled(interaction.state_layer_alpha(), at),
        }
    }

    /// Keadaan interaksi terakhir yang diminta.
    pub fn interaction(&self) -> Interaction {
        self.interaction
    }

    /// Pindah ke keadaan baru mulai `now`. Mengembalikan `true`
    /// bila ada animasi yang perlu digambar (reduced-motion dan
    /// keadaan yang sama mengembalikan `false`).
    pub fn set(&mut self, theme: &Theme, interaction: Interaction, now: Instant) -> bool {
        if interaction == self.interaction && !self.alpha.is_animating(now) {
            return false;
        }
        self.interaction = interaction;
        let target = interaction.state_layer_alpha();
        if reduced_motion(theme) {
            self.alpha = Tween::settled(target, now);
            false
        } else {
            self.alpha = Tween::new(
                self.alpha.value_at(now),
                target,
                now,
                duration::SHORT_2,
                Easing::Standard,
                false,
            );
            true
        }
    }

    /// Opasitas state layer pada `now`.
    pub fn alpha_at(&self, now: Instant) -> f32 {
        self.alpha.value_at(now)
    }

    /// Warna permukaan ter-state-layer pada `now`.
    pub fn color_at(&self, surface: Color, content: Color, now: Instant) -> Color {
        state_layer_color_with_alpha(surface, content, self.alpha_at(now))
    }

    /// Apakah transisi opasitas masih berjalan pada `now`.
    pub fn is_animating(&self, now: Instant) -> bool {
        self.alpha.is_animating(now)
    }

    /// Aksi canvas untuk meminta frame berikutnya selama beranimasi,
    /// `None` saat diam agar aplikasi tidak menggambar ulang sia-sia.
    pub fn redraw_action(&self, now: Instant) -> Option<canvas::Action<ComponentEvent>> {
        self.is_animating(now).then(canvas::Action::request_redraw)
    }
}

// ---------------------------------------------------------------------------
// Ripple
// ---------------------------------------------------------------------------

/// Satu gelombang ripple dari titik tekan: lingkaran membesar dengan
/// easing decelerate sambil memudar, selama [`duration::LONG_1`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ripple {
    origin: Point,
    start: Instant,
    max_radius: f32,
    reduced: bool,
}

impl Ripple {
    /// Ripple baru di `origin` (koordinat lokal permukaan) yang
    /// membesar sampai `max_radius` — biasanya jarak ke sudut
    /// terjauh permukaan, lihat [`Ripple::covering_radius`].
    pub fn new(origin: Point, start: Instant, max_radius: f32, reduced: bool) -> Self {
        Self {
            origin,
            start,
            max_radius: if max_radius.is_finite() {
                max_radius.max(0.0)
            } else {
                0.0
            },
            reduced,
        }
    }

    /// Radius yang menutupi seluruh persegi `size` dari `origin`.
    pub fn covering_radius(origin: Point, size: Size) -> f32 {
        let dx = origin.x.max(size.width - origin.x);
        let dy = origin.y.max(size.height - origin.y);
        (dx * dx + dy * dy).sqrt()
    }

    /// Kemajuan ripple 0.0..=1.0 pada `now`.
    pub fn progress_at(&self, now: Instant) -> f32 {
        if self.reduced {
            return 1.0;
        }
        let elapsed = now.saturating_duration_since(self.start);
        (elapsed.as_secs_f32() / duration::LONG_1.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// Radius lingkaran pada `now`.
    pub fn radius_at(&self, now: Instant) -> f32 {
        self.max_radius * Easing::Decelerate.apply(self.progress_at(now))
    }

    /// Opasitas ripple pada `now`: mulai 12% lalu memudar ke 0.
    pub fn alpha_at(&self, now: Instant) -> f32 {
        0.12 * (1.0 - self.progress_at(now))
    }

    /// Apakah ripple sudah selesai (tidak perlu digambar lagi).
    pub fn is_finished(&self, now: Instant) -> bool {
        self.progress_at(now) >= 1.0
    }

    /// Gambar ripple ke frame canvas dengan warna konten permukaan,
    /// terpotong ke persegi `bounds_size` (sudut membulat permukaan
    /// tidak ikut terpotong; itu batas yang disadari).
    pub fn draw(&self, frame: &mut Frame, bounds_size: Size, content: Color, now: Instant) {
        if self.is_finished(now) {
            return;
        }
        let alpha = self.alpha_at(now);
        let color = iced_color(content.with_alpha((alpha * 255.0).round() as u8));
        let origin = self.origin;
        let radius = self.radius_at(now);
        frame.with_clip(Rectangle::new(Point::ORIGIN, bounds_size), |frame| {
            frame.fill(&Path::circle(origin, radius), color);
        });
    }
}

/// Program canvas lapisan ripple: menangkap titik tekan kiri di
/// dalam batasnya, menggambar gelombang, dan meminta frame
/// berikutnya hanya selama gelombang berjalan. Peristiwa tidak
/// pernah ditangkap (capture), jadi konten di bawahnya tetap
/// menerima klik seperti biasa.
struct RippleProgram {
    content: Color,
    reduced: bool,
}

#[derive(Default)]
struct RippleState {
    ripple: Option<Ripple>,
    now: Option<Instant>,
}

impl canvas::Program<ComponentEvent> for RippleProgram {
    type State = RippleState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<ComponentEvent>> {
        match event {
            canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                if self.reduced {
                    return None;
                }
                let position = cursor.position_in(bounds)?;
                let now = Instant::now();
                state.now = Some(now);
                state.ripple = Some(Ripple::new(
                    position,
                    now,
                    Ripple::covering_radius(position, bounds.size()),
                    false,
                ));
                Some(canvas::Action::request_redraw())
            }
            canvas::Event::Window(iced::window::Event::RedrawRequested(now)) => {
                state.now = Some(*now);
                match state.ripple {
                    Some(ripple) if !ripple.is_finished(*now) => {
                        Some(canvas::Action::request_redraw())
                    }
                    _ => {
                        state.ripple = None;
                        None
                    }
                }
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if let (Some(ripple), Some(now)) = (state.ripple, state.now) {
            ripple.draw(&mut frame, bounds.size(), self.content, now);
        }
        vec![frame.into_geometry()]
    }
}

/// Bungkus konten interaktif dengan lapisan ripple di atasnya.
///
/// `width`/`height` adalah ukuran permukaan (lapisan ripple mengisi
/// persis ukuran itu, jadi berikan ukuran konten yang sebenarnya).
/// `content_color` adalah warna konten permukaan (teks/ikon), yang
/// menjadi warna gelombang. Reduced-motion tema mematikan ripple
/// sepenuhnya: konten dikembalikan apa adanya tanpa lapisan.
pub fn ripple_surface<'a>(
    content: Element<'a, ComponentEvent>,
    theme: &Theme,
    content_color: Color,
    width: f32,
    height: f32,
) -> Element<'a, ComponentEvent> {
    if reduced_motion(theme) {
        return content;
    }
    let overlay: Element<'a, ComponentEvent> = Canvas::new(RippleProgram {
        content: content_color,
        reduced: false,
    })
    .width(Length::Fixed(width.max(0.0)))
    .height(Length::Fixed(height.max(0.0)))
    .into();
    iced::widget::stack(vec![content, overlay]).into()
}

// ---------------------------------------------------------------------------
// Indikator tak tentu yang beranimasi sendiri
// ---------------------------------------------------------------------------

/// Bentuk indikator tak tentu yang digambar [`indeterminate_canvas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndeterminateKind {
    /// Delapan titik berderet dengan jejak memudar (tampilan Spinner
    /// katalog yang lama, kini bergerak sendiri).
    SpinnerDots,
    /// Busur berputar (ProgressIndicator sirkular tak tentu).
    CircularArc,
    /// Segmen meluncur di atas trek (ProgressIndicator linear dan
    /// ProgressBar tak tentu).
    LinearBar,
}

/// Program canvas indikator tak tentu. Selama `active` dan bukan
/// reduced-motion, ia meminta frame berikutnya pada setiap
/// `RedrawRequested`; saat tidak aktif/reduced-motion ia tidak
/// meminta apa pun, jadi aplikasi diam tidak menggambar ulang.
/// Host tidak perlu mengirim tick sama sekali.
struct IndeterminateProgram {
    kind: IndeterminateKind,
    active: bool,
    reduced: bool,
    color: Color,
    track: Color,
    /// Sudut awal derajat (Spinner lama mempertahankan sudutnya).
    base_angle_degrees: f32,
    /// Lama satu putaran/siklus penuh.
    period: Duration,
}

/// Interval minimal antar-frame indikator tak tentu (~60 FPS) agar
/// tidak memaksa redraw pada monitor 120/144+ Hz.
const INDETERMINATE_FRAME_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Default)]
struct IndeterminateState {
    start: Option<Instant>,
    now: Option<Instant>,
    last_frame: Option<Instant>,
    was_active: bool,
}

impl IndeterminateProgram {
    fn animating(&self) -> bool {
        self.active && !self.reduced && !self.period.is_zero()
    }

    /// Fraksi siklus 0.0..1.0 untuk digambar; diam berarti sudut
    /// awal saja (tampilan statis reduced-motion/berhenti).
    fn phase(&self, state: &IndeterminateState) -> f32 {
        let base = (self.base_angle_degrees / 360.0).rem_euclid(1.0);
        if !self.animating() {
            return base;
        }
        match (state.start, state.now) {
            (Some(start), Some(now)) => {
                let elapsed = now.saturating_duration_since(start).as_secs_f32();
                (base + elapsed / self.period.as_secs_f32()).rem_euclid(1.0)
            }
            _ => base,
        }
    }
}

impl canvas::Program<ComponentEvent> for IndeterminateProgram {
    type State = IndeterminateState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        _bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<ComponentEvent>> {
        if !self.animating() {
            // Berhenti total: lupakan awal siklus agar mulai lagi
            // dari sudut awal, dan jangan minta frame apa pun.
            state.was_active = false;
            state.start = None;
            state.last_frame = None;
            return None;
        }
        match event {
            canvas::Event::Window(iced::window::Event::RedrawRequested(now)) => {
                if !state.was_active || state.start.is_none() {
                    state.start = Some(*now);
                }
                state.was_active = true;
                state.now = Some(*now);
                let next_at = match state.last_frame {
                    Some(last)
                        if now.saturating_duration_since(last) < INDETERMINATE_FRAME_INTERVAL =>
                    {
                        last + INDETERMINATE_FRAME_INTERVAL
                    }
                    _ => {
                        state.last_frame = Some(*now);
                        *now + INDETERMINATE_FRAME_INTERVAL
                    }
                };
                Some(canvas::Action::request_redraw_at(next_at))
            }
            _ if state.start.is_none() => {
                // Peristiwa pertama apa pun menyalakan siklus bila
                // RedrawRequested belum sempat lewat.
                let now = Instant::now();
                state.start = Some(now);
                state.now = Some(now);
                state.last_frame = Some(now);
                state.was_active = true;
                Some(canvas::Action::request_redraw_at(
                    now + INDETERMINATE_FRAME_INTERVAL,
                ))
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = bounds.size();
        let mut frame = Frame::new(renderer, size);
        let phase = self.phase(state);
        match self.kind {
            IndeterminateKind::SpinnerDots => {
                // Geometri lama: 8 titik 7px berjarak 4.
                let active = ((phase * 8.0) as usize).min(7);
                for index in 0..8 {
                    let distance = (index + 8 - active) % 8;
                    let alpha = if self.active && !self.reduced {
                        1.0 - (distance as f32 / 8.0) * 0.85
                    } else {
                        0.35
                    };
                    let color = iced_color(self.color.with_alpha((alpha * 255.0).round() as u8));
                    let center = Point::new(3.5 + index as f32 * 11.0, size.height / 2.0);
                    frame.fill(&Path::circle(center, 3.5), color);
                }
            }
            IndeterminateKind::CircularArc => {
                let center = Point::new(size.width / 2.0, size.height / 2.0);
                let radius = (size.width.min(size.height) / 2.0 - 3.0).max(1.0);
                frame.stroke(
                    &Path::circle(center, radius),
                    Stroke::default()
                        .with_color(iced_color(self.track))
                        .with_width(4.0),
                );
                let start = -std::f32::consts::FRAC_PI_2 + phase * std::f32::consts::TAU;
                let sweep = std::f32::consts::TAU * 0.3;
                let arc = Path::new(|builder| {
                    builder.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: iced::Radians(start),
                        end_angle: iced::Radians(start + sweep),
                    });
                });
                frame.stroke(
                    &arc,
                    Stroke::default()
                        .with_color(iced_color(self.color))
                        .with_width(4.0)
                        .with_line_cap(LineCap::Round),
                );
            }
            IndeterminateKind::LinearBar => {
                let radius = size.height / 2.0;
                frame.fill(
                    &Path::rounded_rectangle(Point::ORIGIN, size, radius.into()),
                    iced_color(self.track),
                );
                // Segmen 35% lebar trek meluncur masuk-keluar dengan
                // easing standard, terpotong ke batas trek.
                let segment = size.width * 0.35;
                let travel = Easing::Standard.apply(phase);
                let x = -segment + travel * (size.width + segment);
                let color = iced_color(self.color);
                frame.with_clip(Rectangle::new(Point::ORIGIN, size), |frame| {
                    frame.fill(
                        &Path::rounded_rectangle(
                            Point::new(x, 0.0),
                            Size::new(segment, size.height),
                            radius.into(),
                        ),
                        color,
                    );
                });
            }
        }
        vec![frame.into_geometry()]
    }
}

/// Canvas indikator tak tentu beranimasi sendiri, untuk dipakai
/// Spinner/ProgressIndicator/ProgressBar katalog.
///
/// - `active == false` atau reduced-motion tema: gambar statis,
///   tidak meminta redraw sama sekali.
/// - `active == true`: berputar/meluncur berbasis waktu dan meminta
///   frame berikutnya sendiri; host tidak mengirim tick.
/// - `base_angle_degrees` mempertahankan sudut Spinner lama yang
///   digerakkan `tick` manual; `period` lama satu siklus penuh.
#[allow(clippy::too_many_arguments)]
pub fn indeterminate_canvas<'a>(
    theme: &Theme,
    kind: IndeterminateKind,
    active: bool,
    color: Color,
    track: Color,
    base_angle_degrees: f32,
    period: Duration,
    width: Length,
    height: Length,
) -> Element<'a, ComponentEvent> {
    Canvas::new(IndeterminateProgram {
        kind,
        active,
        reduced: reduced_motion(theme),
        color,
        track,
        base_angle_degrees: if base_angle_degrees.is_finite() {
            base_angle_degrees
        } else {
            0.0
        },
        period,
    })
    .width(width)
    .height(height)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.01,
            "aktual {actual}, harapan {expected}"
        );
    }

    #[test]
    fn easing_ujung_dan_monoton() {
        for easing in [
            Easing::Linear,
            Easing::Standard,
            Easing::Decelerate,
            Easing::Accelerate,
        ] {
            approx(easing.apply(0.0), 0.0);
            approx(easing.apply(1.0), 1.0);
            approx(easing.apply(-1.0), 0.0);
            approx(easing.apply(2.0), 1.0);
            let mut previous = 0.0;
            for step in 1..=20 {
                let value = easing.apply(step as f32 / 20.0);
                assert!(value >= previous, "{easing:?} tidak monoton di {step}");
                previous = value;
            }
        }
    }

    #[test]
    fn easing_karakter_kurva_material() {
        // Decelerate cepat di awal, accelerate lambat di awal,
        // standard di antaranya; nilai tengah baku kurva Material.
        assert!(Easing::Decelerate.apply(0.5) > 0.75);
        assert!(Easing::Accelerate.apply(0.5) < 0.35);
        let standard = Easing::Standard.apply(0.5);
        assert!(standard > 0.6 && standard < 0.85, "standard {standard}");
        approx(Easing::Linear.apply(0.37), 0.37);
    }

    #[test]
    fn tween_berbasis_waktu_dan_selesai() {
        let start = Instant::now();
        let tween = Tween::new(
            0.0,
            100.0,
            start,
            Duration::from_millis(200),
            Easing::Linear,
            false,
        );
        approx(tween.value_at(start), 0.0);
        approx(tween.value_at(start + Duration::from_millis(100)), 50.0);
        assert!(tween.is_animating(start + Duration::from_millis(100)));
        let end = start + Duration::from_millis(500);
        approx(tween.value_at(end), 100.0);
        assert!(!tween.is_animating(end));
    }

    #[test]
    fn tween_reduced_motion_langsung_ke_tujuan() {
        let theme = Theme::hutan_malam().with_reduced_motion(true);
        let start = Instant::now();
        let tween = Tween::for_theme(
            &theme,
            0.0,
            1.0,
            start,
            duration::MEDIUM_2,
            Easing::Standard,
        );
        approx(tween.value_at(start), 1.0);
        assert!(!tween.is_animating(start));
        assert!(reduced_motion(&theme));
    }

    #[test]
    fn tween_retarget_dari_nilai_saat_ini() {
        let start = Instant::now();
        let mut tween = Tween::new(
            0.0,
            100.0,
            start,
            Duration::from_millis(200),
            Easing::Linear,
            false,
        );
        let mid = start + Duration::from_millis(100);
        assert!(tween.retarget(0.0, mid));
        approx(tween.value_at(mid), 50.0);
        approx(tween.value_at(mid + Duration::from_millis(200)), 0.0);
        assert!(!tween.retarget(0.0, mid + Duration::from_millis(200)));
        tween.finish();
        approx(tween.target(), 0.0);
    }

    #[test]
    fn state_layer_opasitas_dan_warna() {
        approx(Interaction::Enabled.state_layer_alpha(), 0.0);
        approx(Interaction::Hover.state_layer_alpha(), 0.08);
        approx(Interaction::Pressed.state_layer_alpha(), 0.10);
        approx(Interaction::Dragged.state_layer_alpha(), 0.16);
        let surface = Color::rgb(0, 0, 0);
        let content = Color::rgb(255, 255, 255);
        assert_eq!(
            state_layer_color(surface, content, Interaction::Enabled),
            surface
        );
        let hover = state_layer_color(surface, content, Interaction::Hover);
        assert!(hover.r > 0 && hover.r < 40);
    }

    #[test]
    fn state_layer_beranimasi_lalu_diam() {
        let theme = Theme::hutan_malam();
        let start = Instant::now();
        let mut layer = AnimatedStateLayer::new(Interaction::Enabled, start);
        assert!(layer.set(&theme, Interaction::Hover, start));
        assert!(layer.is_animating(start));
        assert!(layer.redraw_action(start).is_some());
        let end = start + duration::SHORT_2 + Duration::from_millis(10);
        approx(layer.alpha_at(end), 0.08);
        assert!(!layer.is_animating(end));
        assert!(layer.redraw_action(end).is_none());
        assert!(!layer.set(&theme, Interaction::Hover, end));
    }

    #[test]
    fn state_layer_reduced_motion_tanpa_animasi() {
        let theme = Theme::hutan_malam().with_reduced_motion(true);
        let start = Instant::now();
        let mut layer = AnimatedStateLayer::new(Interaction::Enabled, start);
        assert!(!layer.set(&theme, Interaction::Pressed, start));
        approx(layer.alpha_at(start), 0.10);
        assert!(layer.redraw_action(start).is_none());
    }

    #[test]
    fn ripple_membesar_memudar_lalu_selesai() {
        let start = Instant::now();
        let ripple = Ripple::new(Point::new(10.0, 10.0), start, 100.0, false);
        approx(ripple.radius_at(start), 0.0);
        approx(ripple.alpha_at(start), 0.12);
        let mid = start + duration::LONG_1 / 2;
        assert!(ripple.radius_at(mid) > 50.0);
        assert!(ripple.alpha_at(mid) < 0.12);
        assert!(!ripple.is_finished(mid));
        let end = start + duration::LONG_1;
        approx(ripple.radius_at(end), 100.0);
        approx(ripple.alpha_at(end), 0.0);
        assert!(ripple.is_finished(end));
        // Radius penutup: dari tengah persegi 60x80 ke sudut = 50.
        approx(
            Ripple::covering_radius(Point::new(30.0, 40.0), Size::new(60.0, 80.0)),
            50.0,
        );
        // Reduced-motion: ripple langsung selesai, tidak digambar.
        let tenang = Ripple::new(Point::ORIGIN, start, 100.0, true);
        assert!(tenang.is_finished(start));
    }

    #[test]
    fn token_durasi_berurutan() {
        assert!(duration::SHORT_1 < duration::SHORT_4);
        assert!(duration::SHORT_4 < duration::MEDIUM_2);
        assert!(duration::MEDIUM_2 < duration::LONG_1);
        assert!(duration::LONG_1 < duration::EXTRA_LONG_4);
        assert_eq!(duration::EXTRA_LONG_4, Duration::from_secs(1));
    }

    #[test]
    fn lerp_warna_dan_nilai() {
        approx(lerp(10.0, 20.0, 0.25), 12.5);
        approx(lerp(10.0, 20.0, f32::NAN), 10.0);
        let tengah = lerp_color(Color::rgb(0, 0, 0), Color::rgb(255, 255, 255), 0.5);
        assert!((i32::from(tengah.r) - 128).abs() <= 1);
    }
}
