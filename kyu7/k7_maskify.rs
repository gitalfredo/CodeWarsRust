pub fn maskify(cc: &str) -> String {
    let size = cc.chars().count();
    let arr = cc.char_indices().map(|(i, c)| if size>4 && i<size-4 {'#'} else {c});
    arr.collect()
}