pub fn kalloc<T: Copy>(
    head: Option<T>,
    next: impl FnOnce(T) -> Option<T>,
) -> Option<(T, Option<T>)> {
    match head {
        Some(page) => {
            let successor = next(page);
            Some((page, successor))
        }
        None => None,
    }
}
