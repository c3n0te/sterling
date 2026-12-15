use crate::models::models::{MAX_TELEMETRY_POINTS, Telemetry};
use gpui_kit::component::chart::AreaChart;
use gpui_kit::*;
use std::collections::VecDeque;
use std::time::Duration;
use sysinfo::Gpus;

pub struct GpuView {
    history: VecDeque<Telemetry>,
    tick: usize,
    _gpu_poller: Task<()>,
}

impl GpuView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let history = VecDeque::with_capacity(MAX_TELEMETRY_POINTS);

        let _gpu_poller = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(1000))
                    .await;

                let usage = cx
                    .background_spawn(async move {
                        if let Ok(mut gpus) = Gpus::new_with_refreshed_list() {
                            let _ = gpus
                                .iter()
                                .map(|gpu| gpu.usage().unwrap_or(0.0))
                                .collect::<Vec<_>>();

                            gpus.refresh(true);

                            gpus.iter()
                                .map(|gpu| gpu.usage().unwrap_or(0.0))
                                .collect::<Vec<_>>()
                        } else {
                            vec![]
                        }
                    })
                    .await;

                let _ = this.update(cx, |view, cx| {
                    view.tick += 1;
                    if view.history.len() >= MAX_TELEMETRY_POINTS {
                        view.history.pop_front();
                    }

                    for percentage in usage {
                        view.history.push_back(Telemetry {
                            timestamp: format!("{}s", view.tick),
                            value: percentage,
                        });
                    }

                    cx.notify();
                });
            }
        });

        Self {
            history: history,
            tick: 0,
            _gpu_poller,
        }
    }
}

impl Render for GpuView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let data = self.history.iter().cloned().collect::<Vec<_>>();

        div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .child(
                AreaChart::new(data)
                    .x(|d: &Telemetry| d.timestamp.clone())
                    .y(|d| d.value)
                    .linear()
                    .y_domain(0.0, 100.0)
                    .point_count(MAX_TELEMETRY_POINTS)
                    .x_tick_count(6)
                    .y_tick_count(5),
            )
    }
}
