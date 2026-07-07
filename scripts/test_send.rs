use gpui::*;
fn test(cx: &mut AsyncWindowContext) {
    let mut cx_clone = cx.clone();
    cx.background_executor().spawn(async move {
        let _ = cx_clone.update(|_, _| {});
    });
}
