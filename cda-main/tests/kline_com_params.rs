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

//! Loads the MDD of a K-Line ECU, whose only protocol is KWP2000 over K-Line,
//! the way the CDA does at startup, and checks the K-Line addressing it reads
//! from the com-params.

use std::path::PathBuf;

use cda_interfaces::KLineComParamProvider as _;
use cda_plugin_security::DefaultSecurityPluginData;
use opensovd_cda_lib::{
    config::configfile::{Configuration, EcuConfig},
    mdd::load_databases,
};

fn test_mdd_path(file: &str) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../testcontainer/odx")).join(file)
}

fn kline_config() -> Configuration {
    let mut config = Configuration::default();
    config.ecu.insert(
        "SPDO6000".to_owned(),
        EcuConfig {
            protocol: Some("KWP2000_KLine".to_owned()),
            ..EcuConfig::default()
        },
    );
    config
}

#[tokio::test]
async fn kline_addressing_is_read_from_the_mdd_com_params() {
    let (databases, _file_managers) = load_databases::<DefaultSecurityPluginData>(
        &kline_config(),
        &[test_mdd_path("kline/SPDO6000.mdd")],
        None,
    )
    .await
    .expect("failed to load the K-Line ECU database");
    let ecu = databases
        .get("spdo6000")
        .expect("SPDO6000 was not loaded")
        .read()
        .await;

    assert_eq!(ecu.kline_physical_address(), Some(0x60));
    assert_eq!(ecu.kline_functional_address(), Some(0x33));
    assert_eq!(ecu.kline_tester_address(), Some(0xF1));
    assert_eq!(ecu.kline_baud_rate(), Some(10400));
}

#[tokio::test]
async fn an_mdd_without_kline_com_params_loads_without_kline_addressing() {
    let (databases, _file_managers) = load_databases::<DefaultSecurityPluginData>(
        &kline_config(),
        &[
            test_mdd_path("FLXC1000.mdd"),
            test_mdd_path("kline/SPDO6000.mdd"),
        ],
        None,
    )
    .await
    .expect("failed to load the ECU databases");
    let ecu = databases
        .get("flxc1000")
        .expect("FLXC1000 was not loaded")
        .read()
        .await;

    assert_eq!(ecu.kline_physical_address(), None);
    assert_eq!(ecu.kline_functional_address(), None);
    assert_eq!(ecu.kline_tester_address(), None);
    assert_eq!(ecu.kline_baud_rate(), None);
    assert!(databases.contains_key("spdo6000"));
}
