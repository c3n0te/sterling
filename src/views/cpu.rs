use gpui_kit::component::chart::LineChart;
use gpui_kit::*;
use std::collections::VecDeque;
use std::time::Duration;
use sysinfo::{CpuRefreshKind, RefreshKind, System};

const MAX_TELEMETRY_POINTS: usize = 60;

#[derive(Clone)]
struct Telemetry {
    timestamp: String,
    value: f32,
}

pub struct CpuView {
    history: VecDeque<Telemetry>,
    tick: usize,
    _cpu_poller: Task<()>,
}

impl CpuView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut history = VecDeque::with_capacity(MAX_TELEMETRY_POINTS);
        for i in 0..MAX_TELEMETRY_POINTS {
            history.push_back(Telemetry {
                timestamp: format!("{i}s"),
                value: 0.0,
            });
        }

        let _cpu_poller = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(1000))
                    .await;

                if let Ok(mut sys) = System::new_with_specifics(
                    RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
                ) {
                    let usage = cx
                        .background_spawn(async move {
                            std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
                            sys.refresh_cpu_all();
                            sys.global_cpu_usage()
                        })
                        .await;

                    let _ = this.update(cx, |view, cx| {
                        view.tick += 1;
                        if view.history.len() >= MAX_TELEMETRY_POINTS {
                            view.history.pop_front();
                        }

                        view.history.push_back(Telemetry {
                            timestamp: format!("{}s", view.tick),
                            value: usage,
                        });

                        cx.notify();
                    });
                }
            }
        });

        Self {
            history: history,
            tick: 0,
            _cpu_poller,
        }
    }
}

impl Render for CpuView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let data = self.history.iter().cloned().collect::<Vec<_>>();

        div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .child(
                LineChart::new(data)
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
