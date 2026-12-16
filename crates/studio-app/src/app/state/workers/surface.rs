//! Read the confirmed MediaSDK canvas on the snapshot thread, without a JPEG round trip.
use super::{Color32, ColorImage, PreviewSurface};
use windows::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, HMODULE};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE};
use windows::core::{Interface, Owned};

#[derive(Default)]
pub(super) struct SurfaceReader {
    key: Option<PreviewSurface>,
    texture: Option<Texture>,
    retry_at: Option<std::time::Instant>,
    failures: u8,
    // Kept across scene syncs: creating a D3D11 device per new surface is costly
    // and some drivers do not return all of its memory.
    device: Option<Device>,
}

struct Device {
    device: ID3D11Device1,
    context: ID3D11DeviceContext,
}

impl SurfaceReader {
    pub(super) fn frame(
        &mut self,
        surface: Option<PreviewSurface>,
        size: (u32, u32),
    ) -> Option<ColorImage> {
        // An unsupported device must not trigger adapter enumeration on every frame.
        if self.key != surface
            || self
                .retry_at
                .is_some_and(|at| std::time::Instant::now() >= at)
        {
            self.retry_at = None;
            if self.key != surface {
                self.failures = 0;
            }
            self.key = surface;
            self.texture = None;
            self.texture = surface.and_then(|s| Texture::open(s, &mut self.device));
            // The SDK can publish a handle just before duplication becomes possible.
            // Retry at a bounded rate instead of staying on JPEG until scene switch.
            if surface.is_some() && self.texture.is_none() {
                self.schedule_retry();
            }
        }
        let frame = self.texture.as_ref()?.read(size);
        if frame.is_none() {
            self.texture = None;
            self.device = None;
            // A transient read failure should not force JPEG for the rest of LIVE.
            self.schedule_retry();
        } else {
            self.failures = 0;
        }
        frame
    }

    fn schedule_retry(&mut self) {
        // Bound device creation even when a driver permanently rejects the format.
        let delays = [1, 3, 10];
        self.retry_at = delays
            .get(self.failures as usize)
            .map(|&seconds| std::time::Instant::now() + std::time::Duration::from_secs(seconds));
        self.failures = self.failures.saturating_add(1);
    }
}

struct Texture {
    context: ID3D11DeviceContext,
    source: ID3D11Texture2D,
    staging: ID3D11Texture2D,
    width: usize,
    height: usize,
}

impl Texture {
    fn open(surface: PreviewSurface, cached: &mut Option<Device>) -> Option<Self> {
        // SAFETY: the bridge supplies the SDK server PID and its confirmed NT handle.
        // Only the process handle and local duplicate are owned by this process.
        unsafe {
            let process = Owned::new(OpenProcess(PROCESS_DUP_HANDLE, false, surface.pid).ok()?);
            let mut local = HANDLE::default();
            DuplicateHandle(
                *process,
                HANDLE(surface.handle as *mut _),
                GetCurrentProcess(),
                &mut local,
                0,
                false,
                DUPLICATE_SAME_ACCESS,
            )
            .ok()?;
            let local = Owned::new(local);
            if let Some(texture) = cached.as_ref().and_then(|d| Self::on_device(d, *local)) {
                return Some(texture);
            }
            let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
            // Hybrid laptops may run the SDK on a different GPU from the UI.
            for index in 0.. {
                let adapter = factory.EnumAdapters1(index).ok()?;
                if let Some(device) = Self::create_device(&adapter)
                    && let Some(texture) = Self::on_device(&device, *local)
                {
                    *cached = Some(device);
                    return Some(texture);
                }
            }
        }
        None
    }

    fn create_device(adapter: &IDXGIAdapter1) -> Option<Device> {
        let mut device = None;
        let mut context = None;
        // SAFETY: the adapter outlives the call; out pointers are valid locals.
        unsafe {
            D3D11CreateDevice(
                adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG::default(),
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .ok()?;
        }
        Some(Device {
            device: device?.cast().ok()?,
            context: context?,
        })
    }

    fn on_device(cached: &Device, handle: HANDLE) -> Option<Self> {
        let device = &cached.device;
        // SAFETY: device and duplicate outlive the calls. The staging resource has
        // the source's exact dimensions and format, with only CPU read access.
        unsafe {
            let source: ID3D11Texture2D = device.OpenSharedResource1(handle).ok()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            source.GetDesc(&mut desc);
            if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM
                || desc.MipLevels != 1
                || desc.ArraySize != 1
                || desc.SampleDesc.Count != 1
                || desc.MiscFlags & D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX.0 as u32 != 0
            {
                return None;
            }
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;
            let mut staging = None;
            device
                .CreateTexture2D(&desc, None, Some(&mut staging))
                .ok()?;
            Some(Self {
                context: cached.context.clone(),
                source,
                staging: staging?,
                width: desc.Width as usize,
                height: desc.Height as usize,
            })
        }
    }

    fn read(&self, size: (u32, u32)) -> Option<ColorImage> {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: the textures are compatible, the immediate context is confined to
        // this worker, and each row borrows only initialized BGRA pixels until Unmap.
        unsafe {
            self.context.CopyResource(&self.staging, &self.source);
            self.context
                .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .ok()?;
            let image = scale_bgra(self.width, self.height, size, |y| {
                let row = mapped.pData.cast::<u8>().add(y * mapped.RowPitch as usize);
                std::slice::from_raw_parts(row.cast::<[u8; 4]>(), self.width)
            });
            self.context.Unmap(&self.staging, 0);
            Some(image)
        }
    }
}

// Sample pixel centers with 8-bit fractional weights. Fuse scaling and BGRA conversion
// so a small stage doesn't allocate or upload a full-resolution intermediate frame.
fn scale_bgra<'a>(
    width: usize,
    height: usize,
    target: (u32, u32),
    row: impl Fn(usize) -> &'a [[u8; 4]],
) -> ColorImage {
    let w = (target.0 as usize).clamp(1, width);
    let h = (target.1 as usize).clamp(1, height);
    let mut pixels = crate::win_preview::take_frame_buffer(w * h);
    if (w, h) == (width, height) {
        for y in 0..height {
            pixels.extend(row(y).iter().map(|p| Color32::from_rgb(p[2], p[1], p[0])));
        }
    } else {
        pixels.resize(w * h, Color32::BLACK);
        let dx = (width << 16) / w;
        let x_weights: Vec<(usize, usize, u32)> = (0..w)
            .map(|x| {
                let sx = (x * dx + dx / 2 - 32768) >> 8;
                let i = sx >> 8;
                let j = (i + 1).min(width - 1);
                let fx = (sx & 255) as u32;
                (i, j, fx)
            })
            .collect();
        for y in 0..h {
            let sy = (2 * y + 1) * height * 128 / h - 128;
            let top = row(sy >> 8);
            let bottom = row(((sy >> 8) + 1).min(height - 1));
            let fy = (sy & 255) as u32;
            let inv_fy = 256 - fy;
            let out_row = &mut pixels[y * w..(y + 1) * w];
            for (dst, &(i, j, fx)) in out_row.iter_mut().zip(x_weights.iter()) {
                let inv_fx = 256 - fx;
                let ti = top[i];
                let tj = top[j];
                let bi = bottom[i];
                let bj = bottom[j];
                let channel = |c: usize| {
                    let a = ti[c] as u32 * inv_fx + tj[c] as u32 * fx;
                    let b = bi[c] as u32 * inv_fx + bj[c] as u32 * fx;
                    ((a * inv_fy + b * fy + 32768) >> 16) as u8
                };
                *dst = Color32::from_rgb(channel(2), channel(1), channel(0));
            }
        }
    }
    ColorImage {
        size: [w, h],
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permanent_surface_failure_stops_device_recreation() {
        let mut reader = SurfaceReader::default();
        for _ in 0..3 {
            reader.schedule_retry();
            assert!(reader.retry_at.is_some());
        }
        reader.schedule_retry();
        assert!(reader.retry_at.is_none());
    }

    #[test]
    fn portrait_bgra_keeps_row_order_and_ignores_padding_when_scaled() {
        let rows = [
            [[0, 0, 255, 255], [0, 0, 255, 255], [255; 4]],
            [[0, 255, 0, 255], [0, 255, 0, 255], [255; 4]],
            [[255, 0, 0, 255], [255, 0, 0, 255], [255; 4]],
            [[255, 0, 0, 255], [255, 0, 0, 255], [255; 4]],
        ];
        let row = |y: usize| &rows[y][..2];
        let native = scale_bgra(2, 4, (2, 4), row);
        assert_eq!(native.pixels[0], Color32::RED);
        assert_eq!(native.pixels[7], Color32::BLUE);
        let scaled = scale_bgra(2, 4, (1, 2), row);
        assert_eq!(scaled.size, [1, 2]);
        assert_eq!(
            scaled.pixels,
            [Color32::from_rgb(128, 128, 0), Color32::BLUE]
        );
    }
}
