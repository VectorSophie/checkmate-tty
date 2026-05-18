#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    MoveCursor(Direction),
    SelectOrConfirm,
    Cancel,
    Undo,
    RotateCameraLeft,
    RotateCameraRight,
    PitchCameraUp,
    PitchCameraDown,
    ZoomIn,
    ZoomOut,
    ResetCamera,
    CycleCameraMode,
    ToggleOrbit,
    SetTopDown,
    SetIsometric,
    ToggleHelp,
    ToggleMoveList,
    TogglePerfOverlay,
    Quit,
}
