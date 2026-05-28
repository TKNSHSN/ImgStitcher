use natord;

use crate::model::ImageItem;

pub fn natural_sort(items: &mut [ImageItem]) {
    items.sort_by(|a, b| natord::compare(&a.name, &b.name));
}
