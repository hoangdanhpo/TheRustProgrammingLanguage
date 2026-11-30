//! Section 19 - Bài 143–144: Exercise — Priority iterator
//! Chạy:      cargo run -q -p s19_143_priority_iterator
//! Chạy test: cargo test -p s19_143_priority_iterator

#[derive(Debug, PartialEq, Clone, Copy)]
enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Debug)]
struct Task {
    name: String,
    priority: Priority,
}

impl Task {
    fn new(name: &str, priority: Priority) -> Self {
        Task {
            name: name.to_string(),
            priority,
        }
    }
}

fn execute_task(task: &Task) {
    println!(
        "    Executing {} (Priority: {:?})",
        task.name, task.priority
    );
}

// ── Bước 1 (giảng viên): hàm thường dùng position() trên sub-slice ──
fn execute_task_by_priority(all_tasks: &[Task], start_priority: Priority) {
    let mut index = 0;
    let mut current_priority = start_priority;
    loop {
        if let Some(pos) = all_tasks[index..]
            .iter()
            .position(|task| task.priority == current_priority)
        {
            index += pos + 1; // pos tính TỪ index → cộng dồn, +1 để lần sau bỏ qua task vừa lấy
            execute_task(&all_tasks[index - 1]);
        } else {
            current_priority = match current_priority {
                Priority::High => Priority::Medium,
                Priority::Medium => Priority::Low,
                Priority::Low => break,
            };
            index = 0; // mức mới → quét lại từ đầu
        }
    }
}

// ── Bước 2 (giảng viên): đóng gói thành iterator ────────────────────
struct PriorityIterator<'a> {
    tasks: &'a [Task],
    current_priority: Priority,
    index: usize, // u32 → ⛔ error[E0277]: the type `[Task]` cannot be indexed by `u32`
}

impl<'a> PriorityIterator<'a> {
    fn new(tasks: &'a [Task], start_priority: Priority) -> Self {
        PriorityIterator {
            tasks,
            current_priority: start_priority,
            index: 0,
        }
    }
}

impl<'a> Iterator for PriorityIterator<'a> {
    type Item = &'a Task;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(pos) = self.tasks[self.index..]
                .iter()
                .position(|t| t.priority == self.current_priority)
            {
                self.index += pos + 1;
                return Some(&self.tasks[self.index - 1]); // thiếu & → expected `&Task`, found `Task`
            } else {
                self.current_priority = match self.current_priority {
                    Priority::High => Priority::Medium,
                    Priority::Medium => Priority::Low,
                    Priority::Low => return None, // `None` trần → match arms have incompatible types
                };
                self.index = 0;
            }
        }
    }
}

// ── Bổ sung: cách idiomatic ─────────────────────────────────────────
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Prio {
    High, // khai báo trước → nhỏ hơn → đứng trước khi sort
    Medium,
    Low,
}

fn sorted_names(mut tasks: Vec<(&str, Prio)>) -> Vec<&str> {
    tasks.sort_by_key(|t| t.1); // sort ỔN ĐỊNH: cùng mức giữ thứ tự cũ
    tasks.into_iter().map(|t| t.0).collect()
}

fn sample() -> Vec<Task> {
    vec![
        Task::new("Task-1", Priority::High),
        Task::new("Task-2", Priority::Low),
        Task::new("Task-3", Priority::Medium),
        Task::new("Task-4", Priority::High),
        Task::new("Task-5", Priority::High),
        Task::new("Task-6", Priority::Low),
    ]
}

fn main() {
    let all_tasks = sample();

    println!("[1] execute_task_by_priority(High):");
    execute_task_by_priority(&all_tasks, Priority::High);

    println!("[2] for task in PriorityIterator::new(&all_tasks, High):");
    let prioritized_tasks = PriorityIterator::new(&all_tasks, Priority::High);
    for task in prioritized_tasks {
        execute_task(task);
    }

    println!("[3] bắt đầu từ Medium:");
    for task in PriorityIterator::new(&all_tasks, Priority::Medium) {
        execute_task(task);
    }

    let top2: Vec<&str> = PriorityIterator::new(&all_tasks, Priority::High)
        .take(2)
        .map(|t| t.name.as_str())
        .collect();
    println!("[4] iterator kết hợp adaptor: .take(2) → {top2:?}");

    let idiomatic = sorted_names(vec![
        ("Task-1", Prio::High),
        ("Task-2", Prio::Low),
        ("Task-3", Prio::Medium),
        ("Task-4", Prio::High),
        ("Task-5", Prio::High),
        ("Task-6", Prio::Low),
    ]);
    println!("[5] bổ sung — derive Ord + sort_by_key: {idiomatic:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(start: Priority) -> Vec<String> {
        let tasks = sample();
        PriorityIterator::new(&tasks, start)
            .map(|t| t.name.clone())
            .collect()
    }

    #[test]
    fn high_to_low_and_stable_within_level() {
        assert_eq!(
            vec!["Task-1", "Task-4", "Task-5", "Task-3", "Task-2", "Task-6"],
            order(Priority::High)
        );
    }

    #[test]
    fn start_at_medium_skips_high() {
        assert_eq!(vec!["Task-3", "Task-2", "Task-6"], order(Priority::Medium));
    }

    #[test]
    fn empty_list_returns_none() {
        let empty: Vec<Task> = vec![];
        assert!(
            PriorityIterator::new(&empty, Priority::High)
                .next()
                .is_none()
        );
    }

    #[test]
    fn idiomatic_sort_gives_same_order() {
        let a = sorted_names(vec![
            ("Task-1", Prio::High),
            ("Task-2", Prio::Low),
            ("Task-3", Prio::Medium),
            ("Task-4", Prio::High),
            ("Task-5", Prio::High),
            ("Task-6", Prio::Low),
        ]);
        assert_eq!(order(Priority::High), a);
    }
}
