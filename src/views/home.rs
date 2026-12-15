use crate::views::cpu::CpuView;
use crate::views::disk::DiskView;
use crate::views::gpu::GpuView;
use gpui_kit::component::sidebar::{
    Sidebar, SidebarHeader, SidebarMenu, SidebarMenuItem, SidebarToggleButton,
};
use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    Overview,
    Cpu,
    Memory,
    Network,
    Disk,
    Gpu,
}

pub struct SterlingApp {
    cpu: Entity<CpuView>,
    gpu: Entity<GpuView>,
    disk: Entity<DiskView>,
    active_view: ActiveView,
    sidebar_collapsed: bool,
}

impl SterlingApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let cpu_view = cx.new(CpuView::new);
        let gpu_view = cx.new(GpuView::new);
        let disk_view = cx.new(DiskView::new);

        Self {
            cpu: cpu_view,
            gpu: gpu_view,
            disk: disk_view,
            active_view: ActiveView::Overview,
            sidebar_collapsed: true,
        }
    }

    fn set_view(&mut self, view: ActiveView, cx: &mut Context<Self>) {
        self.active_view = view;
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let collapsed = self.sidebar_collapsed;
        let active = self.active_view;

        Sidebar::new("main_sidebar")
            .collapsed(collapsed)
            .collapsible(true)
            .header(
                SidebarHeader::new().child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .when(!collapsed, |this| {
                            this.child(h_flex().gap_2().items_center().child("Sterling Sysmon"))
                        })
                        .child(
                            SidebarToggleButton::new()
                                .collapsed(collapsed)
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
                        ),
                ),
            )
            .child(
                SidebarMenu::new()
                    .child(
                        SidebarMenuItem::new("Overview")
                            .icon(IconName::BookOpen)
                            .active(active == ActiveView::Overview)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Overview, cx);
                            })),
                    )
                    .child(
                        SidebarMenuItem::new("CPU")
                            .icon(IconName::Cpu)
                            .active(active == ActiveView::Cpu)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Cpu, cx);
                            })),
                    )
                    .child(
                        SidebarMenuItem::new("Memory")
                            .icon(IconName::MemoryStick)
                            .active(active == ActiveView::Memory)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Memory, cx);
                            })),
                    )
                    .child(
                        SidebarMenuItem::new("Network")
                            .icon(IconName::Network)
                            .active(active == ActiveView::Network)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Network, cx);
                            })),
                    )
                    .child(
                        SidebarMenuItem::new("Disk")
                            .icon(IconName::HardDrive)
                            .active(active == ActiveView::Disk)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Disk, cx);
                            })),
                    )
                    .child(
                        SidebarMenuItem::new("GPU")
                            .icon(IconName::LayoutDashboard)
                            .active(active == ActiveView::Gpu)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_view(ActiveView::Gpu, cx);
                            })),
                    ),
            )
    }

    fn render_content(&self, _: &mut Context<Self>) -> impl IntoElement {
        let (title, elem) = match self.active_view {
            ActiveView::Overview => ("Overview", div().into_any()),
            ActiveView::Cpu => ("CPU", self.cpu.clone().into_any_element()),
            ActiveView::Memory => ("Memory", div().into_any()),
            ActiveView::Network => ("Network", div().into_any()),
            ActiveView::Disk => ("Disk", self.disk.clone().into_any_element()),
            ActiveView::Gpu => ("GPU", self.gpu.clone().into_any_element()),
        };

        v_flex()
            .flex_1()
            .size_full()
            .p_6()
            .gap_3()
            .child(div().text_2xl().child(title))
            .child(elem)
    }
}

impl Render for SterlingApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .child(self.render_sidebar(cx))
            .child(self.render_content(cx))
    }
}
