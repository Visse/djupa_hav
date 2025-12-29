use std::sync::Arc;

use anyhow::Context;
use wgpu::{wgc::command, wgt::TextureViewDescriptor};
use winit::{event::WindowEvent, platform::windows::EventLoopBuilderExtWindows};

use crate::wgpu_context::WgpuContext;

mod wgpu_context;

#[derive(Default)]
struct App {
    inner: Option<ActiveApp>,
}

impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        self.inner = Some(
            ActiveApp::resumed(event_loop)
                .context("Failed to create Active App")
                .unwrap(),
        );
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let Some(inner) = &mut self.inner {
            inner.window_event(event_loop, window_id, event);
        }
    }
}

struct ActiveApp {
    window: Arc<winit::window::Window>,
    wgpu_context: WgpuContext,
}

impl ActiveApp {
    fn resumed(event_loop: &winit::event_loop::ActiveEventLoop) -> anyhow::Result<Self> {
        let window = Arc::new(
            event_loop
                .create_window(Default::default())
                .context("Failed to create window")?,
        );
        let wgpu_context =
            WgpuContext::new(window.clone()).context("Failed to create GPU context")?;
        Ok(Self {
            window,
            wgpu_context,
        })
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.paint();
                self.window.request_redraw();
            }
            _ => {}
        }
    }

    fn paint(&mut self) {
        let mut command_enc =
            self.wgpu_context
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Clear"),
                });

        let surface_texture = self.wgpu_context.surface.get_current_texture().unwrap();
        let surface_texture_view = surface_texture
            .texture
            .create_view(&TextureViewDescriptor::default());
        {
            let pass = command_enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface_texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::RED),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.wgpu_context.queue.submit([command_enc.finish()]);
        surface_texture.present();
    }
}

fn main() -> anyhow::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let _rt_guard = rt.enter();

    let event_loop = winit::event_loop::EventLoop::new()?;

    let mut app = App::default();
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
    event_loop.run_app(&mut app)?;

    println!("Shutting down");
    rt.shutdown_timeout(std::time::Duration::from_secs(2));
    Ok(())
}
