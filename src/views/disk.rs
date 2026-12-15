use crate::models::models::{MAX_TELEMETRY_POINTS, Telemetry};
use gpui_kit::component::chart::AreaChart;
use gpui_kit::*;
use std::collections::{HashMap, VecDeque};
use std::time::Duration;
use sysinfo::Disks;

pub struct DiskView {
    histories: HashMap<String, VecDeque<Telemetry>>,
    tick: usize,
    _disk_poller: Task<()>,
}

impl DiskView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut histories = HashMap::new();
        if let Ok(disks) = Disks::new_with_refreshed_list() {
            for disk in &disks {
                histories.insert(
                    String::from(disk.name().to_string_lossy()),
                    VecDeque::with_capacity(MAX_TELEMETRY_POINTS),
                );
            }
        }

        let _disk_poller = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(1000))
                    .await;

                let usage = cx
                    .background_spawn(async move {
                        if let Ok(disks) = Disks::new_with_refreshed_list() {
                            disks
                                .iter()
                                .map(|disk| {
                                    let total = disk.total_space() as f64;
                                    let avail = disk.available_space() as f64;
                                    let used = (total - avail).max(0.0);
                                    let percent = if total > 0.0 {
                                        ((used / total) * 100.0) as f32
                                    } else {
                                        0.0
                                    };
                                    (String::from(disk.name().to_string_lossy()), percent)
                                })
                                .collect::<Vec<_>>()
                        } else {
                            vec![]
                        }
                    })
                    .await;

                let _ = this.update(cx, |view, cx| {
                    view.tick += 1;
                    for (disk_name, history) in &mut view.histories {
                        if history.len() >= MAX_TELEMETRY_POINTS {
                            history.pop_front();
                        }

                        for disk in &usage {
                            if disk_name == &disk.0 {
                                history.push_back(Telemetry {
                                    timestamp: format!("{}s", view.tick),
                                    value: disk.1,
                                });
                            }
                        }
                    }

                    cx.notify();
                });
            }
        });

        Self {
            histories: histories,
            tick: 0,
            _disk_poller,
        }
    }
}

impl Render for DiskView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let data = self.histories.clone();

        div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .children(data.into_iter().map(|(_, history)| {
                AreaChart::new(history)
                    .x(|d: &Telemetry| d.timestamp.clone())
                    .y(|d| d.value)
                    .natural()
                    .y_domain(0.0, 100.0)
                    .point_count(MAX_TELEMETRY_POINTS)
                    .x_tick_count(6)
                    .y_tick_count(5)
            }))
    }
}
