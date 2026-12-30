use super::node::SceneNode;
use super::{Scene, DRAW_OPS_VERSION, SCENE_VERSION};

pub(super) fn validate(scene: &Scene, max_nodes: usize, max_draw_ops: usize) -> Result<(), String> {
    if scene.version != SCENE_VERSION {
        return Err(format!(
            "unsupported scene version {} (expected {})",
            scene.version, SCENE_VERSION
        ));
    }
    let mut nodes = 0usize;
    check_node(&scene.root, max_draw_ops, &mut nodes)?;
    if nodes > max_nodes {
        return Err(format!("scene has {nodes} nodes (max {max_nodes})"));
    }
    Ok(())
}

fn check_node(node: &SceneNode, max_draw_ops: usize, nodes: &mut usize) -> Result<(), String> {
    *nodes += 1;
    match node {
        SceneNode::Split(split) => {
            for child in &split.children {
                check_node(&child.node, max_draw_ops, nodes)?;
            }
        }
        SceneNode::Panel(panel) => check_node(&panel.content, max_draw_ops, nodes)?,
        SceneNode::Draw(draw) => {
            if draw.version != DRAW_OPS_VERSION {
                return Err(format!(
                    "unsupported draw ops version {} (expected {})",
                    draw.version, DRAW_OPS_VERSION
                ));
            }
            if draw.ops.len() > max_draw_ops {
                return Err(format!(
                    "draw node has {} ops (max {max_draw_ops})",
                    draw.ops.len()
                ));
            }
        }
        SceneNode::Text(_)
        | SceneNode::Gauge(_)
        | SceneNode::Bar(_)
        | SceneNode::Sparkline(_)
        | SceneNode::Chart(_)
        | SceneNode::Table(_)
        | SceneNode::ProcessTable(_)
        | SceneNode::Widget(_) => {}
    }
    Ok(())
}
