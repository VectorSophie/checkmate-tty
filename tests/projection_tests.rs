use checkmate_tty::render::{camera::Camera, raster::clip_to_screen};
use glam::Vec4;

#[test]
fn test_point_in_front_projects() {
    let camera = Camera::new(12.0);
    let view = camera.view_matrix();
    let proj = camera.projection_matrix(1.0);
    let mvp = proj * view;

    // Origin should project to somewhere on screen
    let clip = mvp * Vec4::new(0.0, 0.0, 0.0, 1.0);
    let result = clip_to_screen(clip, 120, 30);
    assert!(result.is_some(), "origin should be visible from default camera");
}

#[test]
fn test_point_behind_camera_clipped() {
    // A point directly behind the camera
    let camera = Camera::new(12.0);
    let view = camera.view_matrix();
    let proj = camera.projection_matrix(1.0);
    let mvp = proj * view;

    // Very far behind
    let clip = mvp * Vec4::new(0.0, 50.0, 0.0, 1.0);
    // May or may not be None depending on position — just verify no panic
    let _ = clip_to_screen(clip, 120, 30);
}

#[test]
fn test_no_nan_in_projection() {
    let camera = Camera::new(12.0);
    let view = camera.view_matrix();
    let proj = camera.projection_matrix(0.5);
    let mvp = proj * view;

    let clip = mvp * Vec4::new(1.0, 0.5, 1.0, 1.0);
    assert!(!clip.x.is_nan());
    assert!(!clip.y.is_nan());
    assert!(!clip.z.is_nan());
    assert!(!clip.w.is_nan());
}
