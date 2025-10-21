use slint::{Timer, TimerMode};
use std::time::Duration;
use sysinfo::{Pid, System};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;
    let timer1 = Timer::default();
    let timer2 = Timer::default();

    {
        let mut value = false;
        let main_window = main_window.clone_strong();
        timer1.start(TimerMode::Repeated, Duration::from_nanos(1), move || {
            let data = main_window.global::<Data>();
            data.set_changing_value(value);
            value = !value;
        });
    }

    {
        let pid = Pid::from_u32(std::process::id());
        let mut sys = System::new_all();
        let mut process_memory_max = 0;

        let main_window = main_window.clone_strong();
        timer2.start(
            TimerMode::Repeated,
            sysinfo::MINIMUM_CPU_UPDATE_INTERVAL,
            move || {
                sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), false);
                let data = main_window.global::<Data>();
                if let Some(this) = sys.process(pid) {
                    let process_memory = (this.memory()) as i32;
                    process_memory_max = std::cmp::max(process_memory, process_memory_max);
                    data.set_process_mem(process_memory_max);
                }
            },
        );
    }

    main_window.run()
}
