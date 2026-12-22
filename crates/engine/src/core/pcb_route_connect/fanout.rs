use super::{field, ItemRef, Plan, RouterTool, V2, Waypoint};

pub(super) fn reversed(plan: &Plan, r: &field::Request, tool: &mut RouterTool) -> Option<field::Found> {
    let [front] = r.source[..] else { return None };
    if !r.vias || r.target != [front] || r.layers.len() != 2 || plan.planes() != [front]
        || plan.repair.is_some() || r.guard.is_some() || r.bias.is_some() || r.retry_max.is_some()
        || r.area.is_some() || r.allows.is_some() || r.job.cancelled() || !(3..=64).contains(&plan.connections.len())
    {
        return None;
    }
    let back = *r.layers.iter().find(|&&layer| layer != front)?;
    let vertical = r.from.x.abs_diff(r.to.x) < r.from.y.abs_diff(r.to.y);
    let axes = |p: V2| if vertical { (i64::from(p.y), i64::from(p.x)) } else { (i64::from(p.x), i64::from(p.y)) };
    let (from, to) = (axes(r.from), axes(r.to));
    let ((left, y), (right, u)) = (from.min(to), from.max(to));
    let mut rows = Vec::new();
    for c in &plan.connections {
        let (a, b) = (axes(c.from), axes(c.to));
        if !matches!((c.source, c.target), (ItemRef::Pad { .. }, ItemRef::Pad { .. }))
            || a.min(b).0 != left || a.max(b).0 != right || a.1 + b.1 != y + u || rows.iter().any(|&(_, net)| net == c.net)
        {
            return None;
        }
        rows.push((a.min(b).1, c.net));
    }
    rows.sort_unstable();
    let top = rows[0].0;
    let bottom = rows.last()?.0;
    let pitch = rows[1].0 - top;
    let step = pitch / 2;
    if step < i64::from(r.width) + i64::from(tool.min_clearance()) || rows.windows(2).any(|w| w[1].0 - w[0].0 != pitch) {
        return None;
    }
    let x = right - pitch;
    let bend = x - (bottom - top) - 2 * pitch;
    if bend <= left + pitch {
        return None;
    }
    let offset = (bottom - y) / 2;
    let h = top - pitch - offset;
    let e = right + offset;
    let mut points = Vec::with_capacity(8);
    for (a, b) in [(left + pitch, y), (bend, y), (bend + y - h, h), (e - step, h), (e, h + step), (e, u - step), (e - step, u), (x, u)] {
        let (a, b) = (i32::try_from(a).ok()?, i32::try_from(b).ok()?);
        let at = if vertical { V2::new(b, a) } else { V2::new(a, b) };
        points.push(Waypoint { at, via_to: None, via_size: None, width: None });
    }
    if from > to {
        points.reverse();
    }
    points[0].via_to = Some(back);
    points[7].via_to = Some(front);
    if [points[0].at, points[7].at].iter().any(|&at| (r.no_via)(at) || !tool.via_free(at, r.net, r.diameter, r.drill))
        || points.windows(2).any(|w| !tool.segment_free(w[0].at, w[1].at, back, r.net, r.width))
    {
        return None;
    }
    Some(field::Found { start_layer: front, points, vias: 2, tight: 0, band: Vec::new(), pinches: Vec::new(), work: Default::default() })
}
