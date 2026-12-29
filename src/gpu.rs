use crate::{
    geometry::{Course, Mesh, Vertex, MAX_DYNAMIC_INDICES, MAX_DYNAMIC_VERTICES},
    ui::{Canvas, UiVertex},
};
use glam::{Mat4, Vec4};
use std::{mem::size_of, sync::Arc};
use wgpu::{util::DeviceExt, *};
use winit::window::Window;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Scene {
    pub vp: Mat4,
    pub inv: Mat4,
    pub light: Mat4,
    pub close_light: Mat4,
    pub eye: Vec4,
    pub sun: Vec4,
    pub lens: Vec4,
    pub shutter: Vec4,
    pub sleds: [Vec4; 8],
    pub lamps: [Vec4; 12],
    pub weather: Vec4,
    pub daylight: Vec4,
    pub cloud_layer: Vec4,
    pub fisheye: Vec4,
    pub slalom_guide: Vec4,
    pub piste: Vec4,
    pub jumps: Vec4,
    pub wind: Vec4,
}
pub struct Gpu {
    dev: Device,
    q: Queue,
    surface: Option<Surface<'static>>,
    cfg: SurfaceConfiguration,
    sample_count: u32,
    color: TextureView,
    z: TextureView,
    shadow: TextureView,
    near: TextureView,
    uni: Buffer,
    group: BindGroup,
    shadow_group: BindGroup,
    cloud_field: Texture,
    font: BindGroup,
    sun: RenderPipeline,
    tight: RenderPipeline,
    world: RenderPipeline,
    mist: RenderPipeline,
    sky: RenderPipeline,
    hud: RenderPipeline,
    film: RenderPipeline,
    picture: TextureView,
    film_layout: BindGroupLayout,
    film_group: BindGroup,
    layout: (crate::course::Track, bool),
    course: Course,
    course_v: Buffer,
    course_i: Buffer,
    models_v: Buffer,
    models_i: Buffer,
    ui: Buffer,
}

fn image(dev: &Device, q: &Queue, im: image::RgbaImage, mips: u32) -> TextureView {
    texture(dev, q, im, mips).create_view(&Default::default())
}
fn texture(dev: &Device, q: &Queue, im: image::RgbaImage, mips: u32) -> Texture {
    let (width, height) = im.dimensions();
    let t = dev.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write_mips(q, &t, im);
    t
}
fn write_mips(q: &Queue, t: &Texture, mut level: image::RgbaImage) {
    let mips = t.mip_level_count();
    for mip in 0..mips {
        let (w, h) = level.dimensions();
        q.write_texture(
            TexelCopyTextureInfo {
                texture: t,
                mip_level: mip,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            level.as_raw(),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: None,
            },
            Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        if mip + 1 < mips {
            level = image::imageops::resize(
                &level,
                w / 2,
                h / 2,
                image::imageops::FilterType::Triangle,
            );
        }
    }
}
fn attachment(
    dev: &Device,
    w: u32,
    h: u32,
    format: TextureFormat,
    samples: u32,
    readable: bool,
) -> TextureView {
    dev.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT
            | if readable {
                TextureUsages::TEXTURE_BINDING
            } else {
                TextureUsages::empty()
            },
        view_formats: &[],
    })
    .create_view(&Default::default())
}
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
// Die logarithmische Entfernung im Alphakanal benötigt bei flachen Hängen
// mehr als acht Bit, sonst entstehen konzentrische Schattenringe.
const FILM: TextureFormat = TextureFormat::Rgba16Float;
fn develop(
    dev: &Device,
    width: u32,
    height: u32,
    layout: &BindGroupLayout,
    uni: &Buffer,
) -> (TextureView, BindGroup) {
    let picture = attachment(dev, width, height, FILM, 1, true);
    let sample = dev.create_sampler(&SamplerDescriptor {
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        ..Default::default()
    });
    let film_group = dev.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&picture),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(&sample),
            },
            BindGroupEntry {
                binding: 2,
                resource: uni.as_entire_binding(),
            },
        ],
    });
    (picture, film_group)
}

impl Gpu {
    pub async fn new(
        window: Option<Arc<Window>>,
        width: u32,
        height: u32,
        canvas: &Canvas,
        low: bool,
    ) -> Result<Self, String> {
        let mut settings = InstanceDescriptor::default();
        if std::env::args().any(|arg| arg == "--dx12") {
            settings.backends = Backends::DX12;
        }
        let instance = Instance::new(&settings);
        let surface = window
            .map(|w| instance.create_surface(w))
            .transpose()
            .map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: surface.as_ref(),
                force_fallback_adapter: false,
            })
            .await
            .ok_or("Keine kompatible Grafikkarte gefunden.")?;
        eprintln!(
            "Grafik: {} / {:?}",
            adapter.get_info().name,
            adapter.get_info().backend
        );
        let (dev, q) = adapter
            .request_device(&DeviceDescriptor::default(), None)
            .await
            .map_err(|e| e.to_string())?;
        let cfg = if let Some(s) = &surface {
            let mut cfg = s
                .get_default_config(&adapter, width, height)
                .ok_or("Kein Bildformat verfügbar")?;
            cfg.format = s
                .get_capabilities(&adapter)
                .formats
                .iter()
                .copied()
                .find(|f| !f.is_srgb())
                .unwrap_or(cfg.format);
            cfg.present_mode = PresentMode::AutoVsync;
            s.configure(&dev, &cfg);
            cfg
        } else {
            SurfaceConfiguration {
                usage: TextureUsages::RENDER_ATTACHMENT,
                format: TextureFormat::Rgba8Unorm,
                width,
                height,
                present_mode: PresentMode::AutoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: CompositeAlphaMode::Auto,
                view_formats: vec![],
            }
        };
        let low = low
            || matches!(
                adapter.get_info().device_type,
                DeviceType::IntegratedGpu | DeviceType::Cpu
            );
        let sample_count = if low { 1 } else { 4 };
        let z = attachment(&dev, width, height, DEPTH, sample_count, false);
        let color = attachment(&dev, width, height, FILM, sample_count, false);
        let shadow = attachment(
            &dev,
            if low { 1536 } else { 3072 },
            if low { 1536 } else { 3072 },
            DEPTH,
            1,
            true,
        );
        let near = attachment(
            &dev,
            if low { 768 } else { 1536 },
            if low { 768 } else { 1536 },
            DEPTH,
            1,
            true,
        );
        let linear = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            ..Default::default()
        };
        let cloud_sampler = dev.create_sampler(&linear);
        let sampler = dev.create_sampler(&SamplerDescriptor {
            anisotropy_clamp: if low { 1 } else { 4 },
            ..linear
        });
        let pcf = dev.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let load = |bytes: &[u8], levels| {
            image(
                &dev,
                &q,
                image::load_from_memory(bytes).expect("Textur").to_rgba8(),
                levels,
            )
        };
        let forest = load(include_bytes!("../assets/wald.png"), 7);
        let snow = load(include_bytes!("../assets/snow.jpg"), 9);
        let pano = load(include_bytes!("../assets/tux.jpg"), 1);
        let atlas = image(&dev, &q, canvas.atlas.clone(), 1);
        let banners = image(&dev, &q, crate::ui::banners(), 8);
        let cliff = load(include_bytes!("../assets/fels.jpg"), 9);
        let cliff_n = load(include_bytes!("../assets/fels_n.jpg"), 9);
        let hdr = image::load_from_memory_with_format(
            include_bytes!("../assets/wolken.hdr"),
            image::ImageFormat::Hdr,
        )
        .expect("Himmel")
        .to_rgb32f();
        let cloud_map = image::RgbaImage::from_fn(hdr.width(), hdr.height(), |x, y| {
            let rgb = hdr.get_pixel(x, y).0;
            let col = rgb.map(|c| (255. * (c / (c + 0.42)).sqrt()) as u8);
            image::Rgba([col[0], col[1], col[2], 255])
        });
        let clouds = image(&dev, &q, cloud_map, 1);
        let branches = load(include_bytes!("../assets/wald_astes.png"), 7);
        let grain = load(include_bytes!("../assets/huette-holz.png"), 8);
        let piste = load(include_bytes!("../assets/piste.png"), 11);
        let terrain_light = load(include_bytes!("../assets/alpinlicht.png"), 1);
        let buf = |n: usize, usage| {
            dev.create_buffer(&BufferDescriptor {
                label: None,
                size: n as u64,
                usage: usage | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uni = buf(size_of::<Scene>(), BufferUsages::UNIFORM);
        let models_v = buf(
            MAX_DYNAMIC_VERTICES * size_of::<Vertex>(),
            BufferUsages::VERTEX,
        );
        let models_i = buf(MAX_DYNAMIC_INDICES * 4, BufferUsages::INDEX);
        let ui = buf(130_000 * size_of::<UiVertex>(), BufferUsages::VERTEX);
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let tex = |binding, depth| {
            entry(
                binding,
                BindingType::Texture {
                    sample_type: if depth {
                        TextureSampleType::Depth
                    } else {
                        TextureSampleType::Float { filterable: true }
                    },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
            )
        };
        let samp = |binding| entry(binding, BindingType::Sampler(SamplerBindingType::Filtering));
        let layout = |entries: &[BindGroupLayoutEntry]| {
            dev.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries,
            })
        };
        let global = layout(&[
            entry(
                0,
                BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            samp(1),
            tex(2, false),
            tex(3, false),
            tex(4, false),
            tex(5, false),
            tex(6, false),
            tex(7, false),
            tex(8, false),
            tex(9, false),
            tex(10, false),
            tex(11, false),
            tex(12, false),
        ]);
        let light = layout(&[
            tex(0, true),
            tex(1, true),
            entry(2, BindingType::Sampler(SamplerBindingType::Comparison)),
            tex(3, false),
            samp(4),
        ]);
        let text = layout(&[samp(0), tex(1, false)]);
        let group_fn = |layout: &BindGroupLayout, items: Vec<BindingResource>| {
            dev.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout,
                entries: &items
                    .into_iter()
                    .enumerate()
                    .map(|(i, resource)| BindGroupEntry {
                        binding: i as u32,
                        resource,
                    })
                    .collect::<Vec<_>>(),
            })
        };
        use BindingResource::{Sampler as S, TextureView as T};
        let group = group_fn(
            &global,
            vec![
                uni.as_entire_binding(),
                S(&sampler),
                T(&forest),
                T(&pano),
                T(&snow),
                T(&banners),
                T(&cliff),
                T(&cliff_n),
                T(&clouds),
                T(&branches),
                T(&grain),
                T(&piste),
                T(&terrain_light),
            ],
        );
        let cloud_field = texture(&dev, &q, crate::clouds::field(), 6);
        let field = cloud_field.create_view(&Default::default());
        let shadow_group = group_fn(
            &light,
            vec![T(&shadow), T(&near), S(&pcf), T(&field), S(&cloud_sampler)],
        );
        let font = group_fn(&text, vec![S(&sampler), T(&atlas)]);
        let make_layout = |bind_group_layouts: &[&BindGroupLayout]| {
            dev.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts,
                push_constant_ranges: &[],
            })
        };
        let scene_layout = make_layout(&[&global, &light]);
        let shadow_layout = make_layout(&[&global]);
        let hud_layout = make_layout(&[&text]);
        let film_layout = layout(&[
            tex(0, false),
            samp(1),
            entry(
                2,
                BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
        ]);
        let film_pipeline_layout = make_layout(&[&film_layout, &light]);
        let (picture, film_group) = develop(&dev, width, height, &film_layout, &uni);
        let film_shader = dev.create_shader_module(ShaderModuleDescriptor {
            label: Some("Objektiv"),
            source: ShaderSource::Wgsl(
                concat!(include_str!("film.wgsl"), "\n", include_str!("clouds.wgsl")).into(),
            ),
        });
        let world_shader = dev.create_shader_module(ShaderModuleDescriptor {
            label: Some("Alpinlicht"),
            source: ShaderSource::Wgsl(
                concat!(
                    include_str!("alpine.wgsl"),
                    "\n",
                    include_str!("clouds.wgsl"),
                    "\n",
                    include_str!("piste.wgsl"),
                    "\n",
                    include_str!("kitzbuehel/town.wgsl"),
                )
                .into(),
            ),
        });
        let ui_shader = dev.create_shader_module(include_wgsl!("ui.wgsl"));
        let data = [VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4,3=>Float32x2,4=>Float32],
        }];
        let ui_data = [VertexBufferLayout {
            array_stride: size_of::<UiVertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
        }];
        let make = |layout: &PipelineLayout,
                    vs: &str,
                    fs: &str,
                    buffers: &[VertexBufferLayout],
                    is_shadow: bool,
                    is_ui: bool| {
            let is_film = vs == "film_v";
            let translucent = fs == "mist_f";
            let module = if is_film {
                &film_shader
            } else if is_ui {
                &ui_shader
            } else {
                &world_shader
            };
            let targets = [Some(ColorTargetState {
                format: if is_ui || is_film { cfg.format } else { FILM },
                blend: (is_ui || translucent).then_some(BlendState::ALPHA_BLENDING),
                write_mask: if translucent {
                    ColorWrites::COLOR
                } else {
                    ColorWrites::ALL
                },
            })];
            dev.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(layout),
                vertex: VertexState {
                    module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                fragment: Some(FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: if is_shadow { &[] } else { &targets },
                }),
                primitive: PrimitiveState::default(),
                depth_stencil: (!(is_ui || is_film)).then_some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: !translucent && vs != "sky_v",
                    // Die orthografischen Schattenkarten bleiben vorwärts gerichtet.
                    depth_compare: if is_shadow {
                        CompareFunction::LessEqual
                    } else {
                        CompareFunction::GreaterEqual
                    },
                    stencil: Default::default(),
                    bias: if is_shadow {
                        DepthBiasState {
                            constant: 1,
                            slope_scale: 1.55,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: MultisampleState {
                    count: if is_shadow || is_ui || is_film {
                        1
                    } else {
                        sample_count
                    },
                    ..Default::default()
                },
                multiview: None,
                cache: None,
            })
        };
        let sun = make(&shadow_layout, "shadow_v", "shadow_f", &data, true, false);
        let tight = make(&shadow_layout, "close_v", "shadow_f", &data, true, false);
        let world = make(&scene_layout, "vertex", "fragment", &data, false, false);
        let mist = make(&scene_layout, "vertex", "mist_f", &data, false, false);
        let sky = make(&scene_layout, "sky_v", "sky_f", &[], false, false);
        let hud = make(&hud_layout, "vs", "fs", &ui_data, false, true);
        let film = make(&film_pipeline_layout, "film_v", "film_f", &[], false, false);
        let (course, course_v, course_i) = Self::upload(&dev);
        Ok(Self {
            dev,
            q,
            surface,
            cfg,
            sample_count,
            color,
            z,
            shadow,
            near,
            uni,
            group,
            shadow_group,
            cloud_field,
            font,
            sun,
            tight,
            world,
            mist,
            sky,
            hud,
            film,
            film_layout,
            picture,
            film_group,
            layout: Self::layout(),
            course,
            course_v,
            course_i,
            models_v,
            models_i,
            ui,
        })
    }
    fn upload(dev: &Device) -> (Course, Buffer, Buffer) {
        let mut course = Course::new();
        eprintln!(
            "Statische Geometrie: {} Punkte, {} Dreiecke",
            course.mesh.v.len(),
            course.mesh.i.len() / 3
        );
        let static_buf = |data: &[u8], usage| {
            dev.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents: data,
                usage,
            })
        };
        let course_v = static_buf(bytemuck::cast_slice(&course.mesh.v), BufferUsages::VERTEX);
        let course_i = static_buf(bytemuck::cast_slice(&course.mesh.i), BufferUsages::INDEX);
        course.mesh = Mesh::default();
        (course, course_v, course_i)
    }
    // Abfahrtstore und die blauen Linien sind im statischen Pistenmodell.
    // Beim Slalom enthält dasselbe Modell bereits beide Torsetzungen.
    fn layout() -> (crate::course::Track, bool) {
        (crate::course::active(), crate::race::streif::active_ski())
    }
    pub fn sync_course(&mut self) {
        let selected = Self::layout();
        if self.layout.0 != selected.0 {
            write_mips(&self.q, &self.cloud_field, crate::clouds::field());
        }
        if self.layout != selected {
            (self.course, self.course_v, self.course_i) = Self::upload(&self.dev);
            self.layout = selected;
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.cfg.width = w;
        self.cfg.height = h;
        if let Some(s) = &self.surface {
            s.configure(&self.dev, &self.cfg);
        }
        self.color = attachment(&self.dev, w, h, FILM, self.sample_count, false);
        (self.picture, self.film_group) = develop(&self.dev, w, h, &self.film_layout, &self.uni);
        self.z = attachment(&self.dev, w, h, DEPTH, self.sample_count, false);
    }
    fn draw(&self, pass: &mut RenderPass<'_>, range: std::ops::Range<u32>, n: u32) {
        pass.set_vertex_buffer(0, self.course_v.slice(..));
        pass.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(range, 0, 0..1);
        self.draw_models(pass, n);
    }
    fn draw_models(&self, pass: &mut RenderPass<'_>, n: u32) {
        pass.set_vertex_buffer(0, self.models_v.slice(..));
        pass.set_index_buffer(self.models_i.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..n, 0, 0..1);
    }
    fn encode(
        &self,
        view: &TextureView,
        scene: &Scene,
        m: &Mesh,
        canvas: &Canvas,
        s: f32,
    ) -> CommandEncoder {
        self.q.write_buffer(
            &self.uni,
            0,
            bytemuck::bytes_of(&Scene {
                lens: Vec4::new(
                    scene.lens.x,
                    scene.lens.y,
                    scene.lens.z,
                    if self.sample_count == 1 { 1. } else { 0. },
                ),
                ..*scene
            }),
        );
        self.q
            .write_buffer(&self.models_v, 0, bytemuck::cast_slice(&m.v));
        self.q
            .write_buffer(&self.models_i, 0, bytemuck::cast_slice(&m.i));
        if !m.translucent.is_empty() {
            self.q.write_buffer(
                &self.models_i,
                (m.i.len() * size_of::<u32>()) as u64,
                bytemuck::cast_slice(&m.translucent),
            );
        }
        self.q
            .write_buffer(&self.ui, 0, bytemuck::cast_slice(&canvas.v));
        let mut enc = self.dev.create_command_encoder(&Default::default());
        for (map, pipeline, reach) in [
            (&self.shadow, &self.sun, 124.),
            (&self.near, &self.tight, 14.),
        ] {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[],
                depth_stencil_attachment: Some(depth(map, 1.)),
                ..Default::default()
            });
            p.set_pipeline(pipeline);
            p.set_bind_group(0, &self.group, &[]);
            // Bei der Querung werfen die sonst im Panorama gezeichneten
            // Seile, Stützen und Kabinen weiterhin Schatten auf die Piste.
            for (crossing, range) in &self.course.lifts {
                if (s - crossing).abs() < reach + 65. {
                    p.set_vertex_buffer(0, self.course_v.slice(..));
                    p.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
                    p.draw_indexed(range.clone(), 0, 0..1);
                }
            }
            self.draw(
                &mut p,
                self.course.shadow_range(s, reach * 0.55, reach),
                m.i.len() as u32,
            );
        }
        let aa = self.sample_count > 1;
        {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: if aa { &self.color } else { &self.picture },
                    resolve_target: aa.then_some(&self.picture),
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: if aa { StoreOp::Discard } else { StoreOp::Store },
                    },
                })],
                depth_stencil_attachment: Some(depth(&self.z, 0.)),
                ..Default::default()
            });
            p.set_bind_group(0, &self.group, &[]);
            p.set_bind_group(1, &self.shadow_group, &[]);
            // Das Tiefenbild der Piste verdeckt meist den Großteil des Tals
            // und des Himmels. Die teuren Fernmaterialien erst danach zeichnen.
            p.set_pipeline(&self.world);
            p.set_vertex_buffer(0, self.course_v.slice(..));
            p.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
            self.course.visible(s, false, |indices, mask| {
                p.draw_indexed(indices, 0, mask..mask + 1);
            });
            self.draw_models(&mut p, m.i.len() as u32);
            p.set_vertex_buffer(0, self.course_v.slice(..));
            p.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
            p.draw_indexed(0..self.course.landscape, 0, 0..1);
            p.set_pipeline(&self.sky);
            p.draw(0..3, 0..1);
            p.set_pipeline(&self.mist);
            self.course.visible(s, true, |indices, mask| {
                p.draw_indexed(indices, 0, mask..mask + 1);
            });
            if !m.translucent.is_empty() {
                // Nach dem statischen Gelände liegen die Partikel wieder
                // im dynamischen Modellpuffer. Beide Bindungen wechseln.
                p.set_vertex_buffer(0, self.models_v.slice(..));
                p.set_index_buffer(self.models_i.slice(..), IndexFormat::Uint32);
                let start = m.i.len() as u32;
                p.draw_indexed(start..start + m.translucent.len() as u32, 0, 0..1);
            }
        }
        {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("Optik und HUD"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            p.set_pipeline(&self.film);
            p.set_bind_group(0, &self.film_group, &[]);
            p.set_bind_group(1, &self.shadow_group, &[]);
            p.draw(0..3, 0..1);
            p.set_pipeline(&self.hud);
            p.set_bind_group(0, &self.font, &[]);
            p.set_vertex_buffer(0, self.ui.slice(..));
            p.draw(0..canvas.v.len() as u32, 0..1);
        }
        enc
    }
    pub fn show(&mut self, scene: &Scene, m: &Mesh, canvas: &Canvas, s: f32) {
        let Some(surface) = &self.surface else { return };
        let frame = match surface.get_current_texture() {
            Ok(f) => f,
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                surface.configure(&self.dev, &self.cfg);
                return;
            }
            Err(_) => return,
        };
        let enc = self.encode(
            &frame.texture.create_view(&Default::default()),
            scene,
            m,
            canvas,
            s,
        );
        self.q.submit([enc.finish()]);
        frame.present();
    }
    pub fn reduced(&self) -> bool {
        self.sample_count == 1
    }
    pub fn benchmark(&self, mut next: impl FnMut(&mut dyn FnMut(&Scene, &Mesh, &Canvas, f32))) {
        let dst = attachment(
            &self.dev,
            self.cfg.width,
            self.cfg.height,
            self.cfg.format,
            1,
            false,
        );
        let mut frame = |scene: &Scene, mesh: &Mesh, c: &Canvas, s: f32| {
            let enc = self.encode(&dst, scene, mesh, c, s);
            self.q.submit([enc.finish()]);
        };
        for _ in 0..15 {
            next(&mut frame);
        }
        self.dev.poll(Maintain::Wait);
        let start = std::time::Instant::now();
        for j in 0..300 {
            next(&mut frame);
            if j % 3 == 2 {
                self.dev.poll(Maintain::Wait);
            }
        }
        let seconds = start.elapsed().as_secs_f64();
        eprintln!(
            "300 Bilder, {}x{}, {}x MSAA, {:.1} Bilder/s ({:.2} ms/Bild, ohne Bildschirmausgabe)",
            self.cfg.width,
            self.cfg.height,
            self.sample_count,
            300. / seconds,
            seconds * 1000. / 300.
        );
    }
    pub fn capture(&self, path: &str, scene: &Scene, m: &Mesh, canvas: &Canvas, s: f32) {
        let (w, h) = (self.cfg.width, self.cfg.height);
        let size = Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        };
        let dst = self.dev.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: self.cfg.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let mut enc = self.encode(&dst.create_view(&Default::default()), scene, m, canvas, s);
        let row = (4 * w).div_ceil(256) * 256;
        let buf = self.dev.create_buffer(&BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            dst.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.q.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(MapMode::Read, |r| r.unwrap());
        self.dev.poll(Maintain::Wait);
        let bytes: Vec<u8> = slice
            .get_mapped_range()
            .chunks(row as usize)
            .flat_map(|r| r[..w as usize * 4].iter().copied())
            .collect();
        image::save_buffer(path, &bytes, w, h, image::ColorType::Rgba8).unwrap();
    }
}
fn depth(view: &TextureView, clear: f32) -> RenderPassDepthStencilAttachment<'_> {
    RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations {
            load: LoadOp::Clear(clear),
            store: StoreOp::Store,
        }),
        stencil_ops: None,
    }
}
