//! Nur die aktive Texturstufe im GPU-Speicher halten. Die Fensterauflösung
//! und der Schriftatlas des HUD sind von den Landschaftstexturen unabhängig.
use super::{bind, texture, Quality};
use wgpu::{util::DeviceExt, *};

pub(super) struct Materials {
    pub(super) group: BindGroup,
    layout: BindGroupLayout,
    textures: [Texture; 11],
    quality: Quality,
}

impl Materials {
    pub(super) fn new(
        dev: &Device,
        q: &Queue,
        layout: &BindGroupLayout,
        uni: &Buffer,
        quality: Quality,
    ) -> Self {
        let textures = load(dev, q, quality, None);
        let group = bindings(dev, layout, uni, quality, &textures);
        Self {
            group,
            layout: layout.clone(),
            textures,
            quality,
        }
    }

    pub(super) fn set_quality(&mut self, dev: &Device, q: &Queue, uni: &Buffer, quality: Quality) {
        if (self.quality == Quality::Low) != (quality == Quality::Low) {
            self.textures = load(dev, q, quality, Some(&self.textures));
        } else if self.quality.reduced() == quality.reduced() {
            self.quality = quality;
            return;
        }
        self.group = bindings(dev, &self.layout, uni, quality, &self.textures);
        self.quality = quality;
    }
}

fn bindings(
    dev: &Device,
    layout: &BindGroupLayout,
    uni: &Buffer,
    quality: Quality,
    textures: &[Texture],
) -> BindGroup {
    let sampler = dev.create_sampler(&SamplerDescriptor {
        anisotropy_clamp: if quality.reduced() { 1 } else { 4 },
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: FilterMode::Linear,
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        ..Default::default()
    });
    let views: Vec<_> = textures
        .iter()
        .map(|t| t.create_view(&Default::default()))
        .collect();
    let mut entries = vec![uni.as_entire_binding(), BindingResource::Sampler(&sampler)];
    entries.extend(views.iter().map(BindingResource::TextureView));
    bind(dev, layout, entries)
}

fn load(dev: &Device, q: &Queue, quality: Quality, old: Option<&[Texture; 11]>) -> [Texture; 11] {
    let low = quality == Quality::Low;
    let rgba = |bytes: &[u8], levels: u32, skip: u32| {
        let skip = if low { skip } else { 0 };
        let src = image::load_from_memory(bytes).expect("Textur").into_rgba8();
        let im = if skip > 0 {
            image::imageops::thumbnail(&src, src.width() >> skip, src.height() >> skip)
        } else {
            src
        };
        texture(dev, q, im, levels.saturating_sub(skip).max(1))
    };
    // Unveränderte Texturen wie Pistenrelief und Lichtatlas bei einem
    // Wechsel behalten. Die Reihenfolge folgt den Bindings 2..12 im Shader.
    let keep = |index: usize| old.map(|t| t[index].clone());
    let textures = [
        rgba(include_bytes!("../assets/wald.png"), 7, 1),
        rgba(include_bytes!("../assets/tux.jpg"), 1, 2),
        keep(2).unwrap_or_else(|| rgba(include_bytes!("../assets/snow.jpg"), 9, 0)),
        banners(dev, q, low),
        rgba(include_bytes!("../assets/fels.jpg"), 9, 1),
        rgba(include_bytes!("../assets/fels_n.jpg"), 9, 1),
        keep(6).unwrap_or_else(|| {
            let hdr = image::load_from_memory_with_format(
                include_bytes!("../assets/wolken.hdr"),
                image::ImageFormat::Hdr,
            )
            .expect("Himmel")
            .into_rgb32f();
            let clouds = image::RgbaImage::from_fn(hdr.width(), hdr.height(), |x, y| {
                let col = hdr
                    .get_pixel(x, y)
                    .0
                    .map(|c| (255. * (c / (c + 0.42)).sqrt()) as u8);
                image::Rgba([col[0], col[1], col[2], 255])
            });
            texture(dev, q, clouds, 1)
        }),
        rgba(include_bytes!("../assets/wald_astes.png"), 7, 2),
        rgba(include_bytes!("../assets/huette-holz.png"), 8, 1),
        keep(9).unwrap_or_else(|| rgba(include_bytes!("../assets/piste.png"), 11, 0)),
        keep(10).unwrap_or_else(|| rgba(include_bytes!("../assets/alpinlicht.png"), 1, 0)),
    ];
    let mut bytes = 0u64;
    let mut levels = 0;
    for t in &textures {
        let bpp = t.format().block_copy_size(None).unwrap() as u64;
        levels += t.mip_level_count();
        for mip in 0..t.mip_level_count() {
            bytes += (t.width() >> mip).max(1) as u64 * (t.height() >> mip).max(1) as u64 * bpp;
        }
    }
    eprintln!(
        "Materialien {}: {} Texturen, {levels} Mip-Ebenen, {bytes} Byte Nutzdaten ({:.2} MiB)",
        quality.label(),
        textures.len(),
        bytes as f64 / 1048576.
    );
    textures
}

// Der Shader benötigt bei den Schildern nur die Deckkraft der Schrift.
fn banners(dev: &Device, q: &Queue, low: bool) -> Texture {
    let mut im = crate::ui::banners();
    if low {
        im = image::imageops::thumbnail(&im, im.width() / 2, im.height() / 2);
    }
    let levels = if low { 7 } else { 8 };
    let size = Extent3d {
        width: im.width(),
        height: im.height(),
        depth_or_array_layers: 1,
    };
    let mut data = Vec::with_capacity(im.len() * 4 / 3);
    for mip in 0..levels {
        data.extend_from_slice(im.as_raw());
        if mip + 1 < levels {
            im = image::imageops::resize(
                &im,
                im.width() / 2,
                im.height() / 2,
                image::imageops::FilterType::Triangle,
            );
        }
    }
    dev.create_texture_with_data(
        q,
        &TextureDescriptor {
            label: Some("Banden und Startbeschriftung"),
            size,
            mip_level_count: levels,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        util::TextureDataOrder::LayerMajor,
        &data,
    )
}
