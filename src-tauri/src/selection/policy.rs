pub(crate) fn matches_drag_edges(
    press: (i32, i32),
    release: (i32, i32),
    first: [f64; 4],
    last: [f64; 4],
) -> bool {
    let near = |(x, y): (i32, i32), [left, top, width, height]: [f64; 4], right: bool| {
        let edge = left + if right { width } else { 0.0 };
        let tolerance = (height * 0.5).clamp(3.0, 16.0);
        width > 0.0
            && height > 0.0
            && (f64::from(x) - edge).abs() <= tolerance
            && f64::from(y) >= top - tolerance
            && f64::from(y) <= top + height + tolerance
    };
    [false, true].into_iter().any(|rtl| {
        (near(press, first, rtl) && near(release, last, !rtl))
            || (near(release, first, rtl) && near(press, last, !rtl))
    })
}

pub(crate) fn source_copy(
    baseline: u32,
    current: u32,
    pid: Option<u32>,
    root: Option<(isize, bool)>,
    source: (u32, isize),
) -> bool {
    baseline != 0
        && current != 0
        && current != baseline
        && pid == Some(source.0)
        && root.is_some_and(|(window, visible)| window == source.1 || !visible)
}

pub(crate) fn select_text<E>(
    native: Option<String>,
    copied: Result<String, E>,
    unavailable: impl FnOnce(&E) -> bool,
) -> Result<String, E> {
    match copied {
        Err(error) if unavailable(&error) => native.ok_or(error),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn drag_edges_support_both_directions_and_reject_offset_ranges() {
        let rect = [100., 30., 80., 12.];
        assert!(super::matches_drag_edges((180, 36), (100, 36), rect, rect));
        assert!(!super::matches_drag_edges((124, 36), (204, 36), rect, rect));
    }
    #[test]
    fn clipboard_change_accepts_source_window_or_same_process_hidden_helper() {
        let source = (1, 5);
        assert!(super::source_copy(2, 3, Some(1), Some((5, true)), source));
        assert!(!super::source_copy(2, 2, Some(1), Some((5, true)), source));
        assert!(!super::source_copy(2, 3, Some(1), Some((6, true)), source));
        assert!(super::source_copy(2, 3, Some(1), Some((6, false)), source));
        assert!(!super::source_copy(2, 2, Some(1), Some((6, false)), source));
        assert!(!super::source_copy(2, 3, Some(2), Some((6, false)), source));
        assert!(!super::source_copy(2, 3, Some(1), None, source));
        assert!(!super::source_copy(2, 3, None, None, source));
    }
    #[test]
    fn copy_wins_and_only_unavailability_allows_native_fallback() {
        let native = || Some("ecture of dis".to_owned());
        let unavailable = |e: &&str| *e == "unavailable";
        assert_eq!(
            super::select_text(native(), Ok("distributed".into()), unavailable).as_deref(),
            Ok("distributed")
        );
        assert_eq!(
            super::select_text(native(), Err("external write"), unavailable),
            Err("external write")
        );
        assert_eq!(
            super::select_text(native(), Err("unavailable"), unavailable),
            Ok(native().unwrap())
        );
        assert_eq!(
            super::select_text(None, Err("unavailable"), unavailable),
            Err("unavailable")
        );
    }
}
