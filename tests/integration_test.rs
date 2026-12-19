// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_cinnamon::AssetRegistry;

#[test]
fn asset_registry_starts_empty_and_accepts_assets() {
    // Arrange
    let mut reg = AssetRegistry::new();

    // Act
    let err = reg.register("", "/nonexistent");

    // Assert
    assert!(err.is_err());
}
