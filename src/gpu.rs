#[path = "low_materials.rs"]
mod low_materials;
use crate::{
    geometry::{Course, Mesh, Vertex, MAX_DYNAMIC_INDICES, MAX_DYNAMIC_VERTICES},
    graphics::Quality,
    ui::{Canvas, UiVertex},
};
use glam::{Mat4, Vec4};
use std::{cell::OnceCell, mem::size_of, sync::Arc};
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
    quality: Quality,
    integrated: bool,
    targets: Targets,
    shadows: Shadows,
    light_layout: BindGroupLayout,
    uni: Buffer,
    materials: low_materials::Materials,
    cloud_field: Texture,
    font: BindGroup,
    sun: RenderPipeline,
    tight: RenderPipeline,
    scenes: ScenePipelines,
    hud: RenderPipeline,
    film: RenderPipeline,
    film_layout: BindGroupLayout,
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
struct Targets {
    color: Option<TextureView>,
    z: TextureView,
    picture: TextureView,
    film_group: BindGroup,
}

fn develop(
    dev: &Device,
    width: u32,
    height: u32,
    layout: &BindGroupLayout,
    uni: &Buffer,
    quality: Quality,
) -> Targets {
    let samples = quality.samples();
    let z = attachment(dev, width, height, DEPTH, samples, false);
    let color = (samples > 1).then(|| attachment(dev, width, height, FILM, samples, false));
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
    Targets {
        color,
        z,
        picture,
        film_group,
    }
}

fn bind(dev: &Device, layout: &BindGroupLayout, items: Vec<BindingResource>) -> BindGroup {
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
}

struct Shadows {
    far: TextureView,
    near: TextureView,
    group: BindGroup,
}

impl Shadows {
    fn new(dev: &Device, layout: &BindGroupLayout, clouds: &Texture, size: u32) -> Self {
        use BindingResource::{Sampler as S, TextureView as T};
        let far_size = if size == Quality::Low.shadow_size() {
            1
        } else {
            size
        };
        let far = attachment(dev, far_size, far_size, DEPTH, 1, true);
        let near = attachment(dev, size / 2, size / 2, DEPTH, 1, true);
        let pcf = dev.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });

        let field = clouds.create_view(&Default::default());
        let sampler = dev.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            ..Default::default()
        });
        let group = bind(
            dev,
            layout,
            vec![T(&far), T(&near), S(&pcf), T(&field), S(&sampler)],
        );
        Self { far, near, group }
    }
}

// Die Lichtprojektion auf ganze Texel der jeweils aktiven Schattenkarte rasten.
fn align_shadow(mut mat: Mat4, size: u32) -> Mat4 {
    let half = size as f32 * 0.5;
    mat.w_axis.x = (mat.w_axis.x * half).round() / half;
    mat.w_axis.y = (mat.w_axis.y * half).round() / half;
    mat
}

const VERTICES: &[VertexBufferLayout] = &[VertexBufferLayout {
    array_stride: size_of::<Vertex>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4,3=>Float32x2,4=>Float32],
}];

fn pipeline(
    dev: &Device,
    layout: &PipelineLayout,
    module: &ShaderModule,
    format: TextureFormat,
    (vs, fs): (&str, &str),
    buffers: &[VertexBufferLayout],
    sample_count: u32,
) -> RenderPipeline {
    let is_shadow = fs == "shadow_f";
    let is_ui = vs == "vs";
    let is_film = vs == "film_v";
    let translucent = fs == "mist_f";
    let targets = [Some(ColorTargetState {
        format,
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
            count: sample_count,
            ..Default::default()
        },
        multiview: None,
        cache: None,
    })
}

// Die Pipeline-Varianten werden erst bei der ersten Nutzung der Stufe angelegt.
struct ScenePipelines {
    shader: ShaderModule,
    layout: PipelineLayout,
    low: OnceCell<ScenePasses>,
    single: OnceCell<ScenePasses>,
    msaa: OnceCell<ScenePasses>,
}
struct ScenePasses {
    world: RenderPipeline,
    // Die kleinen Shader sparen auf integrierten GPUs Register und Texturzugriffe.
    rider: Option<RenderPipeline>,
    landscape: Option<RenderPipeline>,
    mist: RenderPipeline,
    sky: RenderPipeline,
}
impl ScenePipelines {
    fn get(&self, dev: &Device, quality: Quality) -> &ScenePasses {
        let samples = quality.samples();
        let slot = if quality == Quality::Low {
            &self.low
        } else if samples == 1 {
            &self.single
        } else {
            &self.msaa
        };
        slot.get_or_init(|| {
            let make = |vs, fs, data| {
                pipeline(
                    dev,
                    &self.layout,
                    &self.shader,
                    FILM,
                    (vs, fs),
                    data,
                    samples,
                )
            };
            ScenePasses {
                world: make(
                    "vertex",
                    if quality == Quality::Low {
                        "low_fragment"
                    } else {
                        "fragment"
                    },
                    VERTICES,
                ),
                rider: (quality == Quality::Low).then(|| make("vertex", "low_rider", VERTICES)),
                landscape: (quality == Quality::Low)
                    .then(|| make("vertex", "low_scenery", VERTICES)),
                mist: make("vertex", "mist_f", VERTICES),
                sky: make("sky_v", "sky_f", &[]),
            }
        })
    }
}

impl Gpu {
    pub async fn new(
        window: Option<Arc<Window>>,
        width: u32,
        height: u32,
        canvas: &Canvas,
        requested: Quality,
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
        let integrated = matches!(
            adapter.get_info().device_type,
            DeviceType::IntegratedGpu | DeviceType::Cpu
        );
        let quality = requested.resolve(integrated);
        let linear = SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            ..Default::default()
        };
        let atlas = image(&dev, &q, canvas.atlas.clone(), 1);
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
        use BindingResource::{Sampler as S, TextureView as T};
        let materials = low_materials::Materials::new(&dev, &q, &global, &uni, quality);
        let linear_sampler = dev.create_sampler(&linear);
        let cloud_field = texture(&dev, &q, crate::clouds::field(), 6);
        let shadows = Shadows::new(&dev, &light, &cloud_field, quality.shadow_size());
        let font = bind(&dev, &text, vec![S(&linear_sampler), T(&atlas)]);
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
        let targets = develop(&dev, width, height, &film_layout, &uni, quality);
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
                    "\n",
                    include_str!("low.wgsl"),
                )
                .into(),
            ),
        });
        let ui_shader = dev.create_shader_module(include_wgsl!("ui.wgsl"));
        let ui_data = [VertexBufferLayout {
            array_stride: size_of::<UiVertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
        }];
        let shadow = |vs| {
            pipeline(
                &dev,
                &shadow_layout,
                &world_shader,
                cfg.format,
                (vs, "shadow_f"),
                VERTICES,
                1,
            )
        };
        let sun = shadow("shadow_v");
        let tight = shadow("close_v");
        let hud = pipeline(
            &dev,
            &hud_layout,
            &ui_shader,
            cfg.format,
            ("vs", "fs"),
            &ui_data,
            1,
        );
        let film = pipeline(
            &dev,
            &film_pipeline_layout,
            &film_shader,
            cfg.format,
            ("film_v", "film_f"),
            &[],
            1,
        );
        let scenes = ScenePipelines {
            shader: world_shader,
            layout: scene_layout,
            low: OnceCell::new(),
            single: OnceCell::new(),
            msaa: OnceCell::new(),
        };
        scenes.get(&dev, quality);
        let (course, course_v, course_i) = Self::upload(&dev, quality);
        Ok(Self {
            dev,
            q,
            surface,
            cfg,
            quality,
            integrated,
            targets,
            shadows,
            light_layout: light,
            uni,
            materials,
            cloud_field,
            font,
            sun,
            tight,
            scenes,
            hud,
            film,
            film_layout,
            layout: Self::layout(),
            course,
            course_v,
            course_i,
            models_v,
            models_i,
            ui,
        })
    }
    fn upload(dev: &Device, quality: Quality) -> (Course, Buffer, Buffer) {
        let mut course = Course::for_quality(quality == Quality::Low);
        eprintln!(
            "Statische Geometrie: {} Punkte, {} Dreiecke inkl. Detailstufen, {:.2} MiB",
            course.mesh.v.len(),
            course.mesh.i.len() / 3,
            (std::mem::size_of_val(course.mesh.v.as_slice())
                + std::mem::size_of_val(course.mesh.i.as_slice())) as f64
                / 1048576.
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
            (self.course, self.course_v, self.course_i) = Self::upload(&self.dev, self.quality);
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
        self.targets = develop(&self.dev, w, h, &self.film_layout, &self.uni, self.quality);
    }

    pub fn set_quality(&mut self, requested: Quality) {
        let quality = requested.resolve(self.integrated);
        if self.quality == quality {
            return;
        }
        self.materials
            .set_quality(&self.dev, &self.q, &self.uni, quality);
        if (self.quality == Quality::Low) != (quality == Quality::Low) {
            (self.course, self.course_v, self.course_i) = Self::upload(&self.dev, quality);
            self.layout = Self::layout();
        }
        self.scenes.get(&self.dev, quality);
        let (w, h) = (self.cfg.width, self.cfg.height);
        if quality.samples() != self.quality.samples() {
            self.targets = develop(&self.dev, w, h, &self.film_layout, &self.uni, quality);
        }
        self.shadows = Shadows::new(
            &self.dev,
            &self.light_layout,
            &self.cloud_field,
            quality.shadow_size(),
        );
        self.quality = quality;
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
        let size = self.quality.shadow_size();
        let scenery = self.course.scenery(self.quality == Quality::Low);
        let materials = &self.materials.group;
        let passes = self.scenes.get(&self.dev, self.quality);
        self.q.write_buffer(
            &self.uni,
            0,
            bytemuck::bytes_of(&Scene {
                light: align_shadow(scene.light, size),
                close_light: align_shadow(scene.close_light, size / 2),
                lens: Vec4::new(
                    scene.lens.x,
                    scene.lens.y,
                    scene.lens.z,
                    match self.quality {
                        Quality::Low => 2.,
                        Quality::Medium => 1.,
                        _ => 0.,
                    },
                ),
                ..*scene
            }),
        );
        self.q
            .write_buffer(&self.models_v, 0, bytemuck::cast_slice(&m.v));
        self.q
            .write_buffer(&self.models_i, 0, bytemuck::cast_slice(&m.i));
        if !m.shadow_only.is_empty() {
            self.q.write_buffer(
                &self.models_i,
                ((m.i.len() + m.translucent.len()) * size_of::<u32>()) as u64,
                bytemuck::cast_slice(&m.shadow_only),
            );
        }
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
        for (map, pipeline, reach, draw) in [
            (
                &self.shadows.far,
                &self.sun,
                124.,
                self.quality != Quality::Low,
            ),
            (&self.shadows.near, &self.tight, 14., true),
        ] {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[],
                depth_stencil_attachment: Some(depth(map, 1.)),
                ..Default::default()
            });
            // Das gebackene Geländelicht deckt in Niedrig die Ferne ab.
            // Die hintere Karte bleibt leer, die nahe behält die fahrenden
            // Modelle und die Schatten unmittelbar neben der Piste.
            if !draw {
                continue;
            }
            p.set_pipeline(pipeline);
            p.set_bind_group(0, materials, &[]);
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
                scenery.shadow_range(s, reach * 0.55, reach),
                m.i.len() as u32,
            );
            if !m.shadow_only.is_empty() {
                let start = (m.i.len() + m.translucent.len()) as u32;
                p.draw_indexed(start..start + m.shadow_only.len() as u32, 0, 0..1);
            }
        }
        let targets = &self.targets;
        {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: targets.color.as_ref().unwrap_or(&targets.picture),
                    resolve_target: targets.color.as_ref().map(|_| &targets.picture),
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: if targets.color.is_some() {
                            StoreOp::Discard
                        } else {
                            StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: Some(depth(&targets.z, 0.)),
                ..Default::default()
            });
            p.set_bind_group(0, materials, &[]);
            p.set_bind_group(1, &self.shadows.group, &[]);
            // Das Tiefenbild der Piste verdeckt meist den Großteil des Tals
            // und des Himmels. Die teuren Fernmaterialien erst danach zeichnen.
            p.set_pipeline(&passes.world);
            p.set_vertex_buffer(0, self.course_v.slice(..));
            p.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
            scenery.visible(s, None, scene.vp, scene.eye.truncate(), |indices, mask| {
                p.draw_indexed(indices, 0, mask..mask + 1);
            });
            if let Some(rider) = &passes.rider {
                p.set_pipeline(rider);
            }
            self.draw_models(&mut p, m.i.len() as u32);
            if let Some(landscape) = &passes.landscape {
                p.set_pipeline(landscape);
            }
            p.set_vertex_buffer(0, self.course_v.slice(..));
            p.set_index_buffer(self.course_i.slice(..), IndexFormat::Uint32);
            scenery.landscape(scene.vp, scene.eye.truncate(), |range| {
                p.draw_indexed(range, 0, 0..1);
            });
            p.set_pipeline(&passes.sky);
            p.draw(0..3, 0..1);
            p.set_pipeline(&passes.mist);
            scenery.visible(
                s,
                Some(&self.course.nets),
                scene.vp,
                scene.eye.truncate(),
                |indices, mask| {
                    p.draw_indexed(indices, 0, mask..mask + 1);
                },
            );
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
            p.set_bind_group(0, &targets.film_group, &[]);
            p.set_bind_group(1, &self.shadows.group, &[]);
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
    pub fn quality(&self) -> Quality {
        self.quality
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
            "{} | 300 Bilder, {}x{}, {}x MSAA, {:.1} Bilder/s ({:.2} ms/Bild, ohne Bildschirmausgabe)",
            self.quality.label(),
            self.cfg.width,
            self.cfg.height,
            self.quality.samples(),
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
