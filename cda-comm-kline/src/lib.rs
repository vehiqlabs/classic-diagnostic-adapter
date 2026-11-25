/*
 * SPDX-FileCopyrightText: 2026 Copyright (c) Contributors to the Eclipse Foundation
 *
 * See the NOTICE file(s) distributed with this work for additional
 * information regarding copyright ownership.
 *
 * This program and the accompanying materials are made available under the
 * terms of the Apache License Version 2.0 which is available at
 * https://www.apache.org/licenses/LICENSE-2.0
 *
 * SPDX-License-Identifier: Apache-2.0
 */

//! K-Line (ISO 14230 / ISO 9141-2) communication layer for the CDA.

/// The `[kline]` configuration section.
pub mod config;

#[cfg(feature = "kline")]
mod gateway;
#[cfg(feature = "kline")]
pub use gateway::{
    KLineDiagGateway, KLineEcuAddressing, KLineTopology, data_link, derive_kline_topology, error,
    init, timing,
};

/// Without the `kline` feature there is no K-Line transport: the router's
/// K-Line slot takes the transport-neutral
/// [`DummyGateway`](cda_interfaces::DummyGateway).
#[cfg(not(feature = "kline"))]
pub type KLineDiagGateway = cda_interfaces::DummyGateway;
