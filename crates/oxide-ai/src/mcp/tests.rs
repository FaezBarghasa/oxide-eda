use super::*;

    use super::*;

    #[test]
    fn test_list_tools() {
        let tools = McpServer::list_tools();
        // H3 judge ratchet: the MCP tool listing grows per phase —
        // this floor RISES with every phase that adds tools (18 → 24
        // by Phase G/H: mid_drc/export_mcad in B, parse_dru in D,
        // export_sim_deck/measure_distance/harness_validate in E/F,
        // design_review in I). Never lower it; raise it in the phase
        // that adds the tool.
        const MCP_TOOL_FLOOR: usize = 27;
        assert!(
            tools.len() >= MCP_TOOL_FLOOR,
            "the MCP tool listing regressed below its ratchet floor: {} < {MCP_TOOL_FLOOR}",
            tools.len()
        );
        assert!(tools.iter().any(|t| t.name == "read_pcb"));
        assert!(tools.iter().any(|t| t.name == "place_component"));
        assert!(tools.iter().any(|t| t.name == "altium_catalog_search"));
        assert!(
            tools.iter().any(|t| t.name == "mid_drc"),
            "the 3D MID DRC tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "variant_bom"),
            "the J2 variant BOM tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "quicknav"),
            "the J3 QuickNav tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "export_mcad"),
            "the MCAD bridge tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "export_sim_deck"),
            "the Phase E deck-export tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "measure_distance"),
            "the C11 measure tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "harness_validate"),
            "the F1 harness tool must be listed"
        );
        assert!(
            tools.iter().any(|t| t.name == "design_review"),
            "the I6 agentic design-review tool must be listed"
        );
    }

    /// Two overlapping top-layer footprints — their pad-derived bodies
    /// collide, so `mid_drc` must report both references.
    fn collision_board() -> PcbBoard {
        use oxide_types::pcb::{Footprint, Pad, PadNet, PadShape, PadType, Point};
        let mut board = PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(40.0, 0.0),
                Point::new(40.0, 30.0),
                Point::new(0.0, 30.0),
            ],
            ..PcbBoard::default()
        };
        for (reference, x) in [("U1", 20.0), ("U2", 20.5)] {
            board.footprints.push(Footprint {
                uuid: Uuid::new_v4(),
                reference: reference.to_string(),
                value: "X".to_string(),
                footprint_id: "Package_SO:SOIC-8".to_string(),
                position: Point::new(x, 15.0),
                rotation: 0.0,
                layer: "TopCopper".to_string(),
                locked: false,
                properties: Vec::new(),
                pads: vec![Pad {
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(0.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: Default::default(),
                }],
                graphics: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            });
        }
        board
    }

    #[test]
    fn test_mcp_mid_drc_reports_colliding_bodies() {
        let board = collision_board();
        let req = McpRequest {
            id: Value::Number(1.into()),
            method: "tools/call".to_string(),
            params: json!({ "name": "mid_drc", "arguments": {} }),
        };
        let res = McpServer::handle_request(&req, None, Some(&board));
        assert!(res.error.is_none(), "mid_drc must succeed: {:?}", res.error);
        let result = res.result.expect("result present");
        assert_eq!(result["pass"], false, "overlapping bodies must collide");
        let colliding = result["colliding"].as_array().expect("colliding list");
        assert!(
            colliding.len() >= 2,
            "both bodies must be reported: {colliding:?}"
        );
    }

    /// J2 — the variant BOM tool: DNP references drop out of the fitted
    /// rows, the variant name is echoed, and a missing `variant` is a
    /// structured -32602 (never a panic).
    #[test]
    fn test_mcp_variant_bom_omits_dnp_references() {
        let board = collision_board();
        let req = McpRequest {
            id: Value::Number(1.into()),
            method: "tools/call".to_string(),
            params: json!({
                "name": "variant_bom",
                "arguments": { "variant": "Low Cost", "dnp": ["U1"] }
            }),
        };
        let res = McpServer::handle_request(&req, None, Some(&board));
        assert!(
            res.error.is_none(),
            "variant_bom must succeed: {:?}",
            res.error
        );
        let result = res.result.expect("result present");
        assert_eq!(result["variant"], "Low Cost");
        assert_eq!(result["dnp_count"], 1);
        let rows = result["rows"].as_array().expect("rows");
        for row in rows {
            if row["reference"] == "U1" {
                assert_eq!(row["dnp"], true, "U1 is DNP in this variant");
            }
        }
        let fitted = rows.iter().filter(|r| r["dnp"] == false).count();
        assert_eq!(
            result["fitted_count"], fitted,
            "fitted_count must match the non-DNP rows"
        );

        // Missing `variant` → structured invalid-params, not a panic.
        let bad = McpRequest {
            id: Value::Number(2.into()),
            method: "tools/call".to_string(),
            params: json!({ "name": "variant_bom", "arguments": {} }),
        };
        let res = McpServer::handle_request(&bad, None, Some(&board));
        let err = res.error.expect("a missing variant must report an error");
        assert_eq!(err.code, -32602, "invalid params code: {err:?}");
        assert!(
            err.message.contains("variant"),
            "the error must name the missing parameter: {err:?}"
        );
    }

    #[test]
    fn test_mcp_export_mcad_returns_all_three_artifacts() {
        let board = collision_board();
        let req = McpRequest {
            id: Value::Number(1.into()),
            method: "tools/call".to_string(),
            params: json!({ "name": "export_mcad", "arguments": {} }),
        };
        let res = McpServer::handle_request(&req, None, Some(&board));
        assert!(
            res.error.is_none(),
            "export_mcad must succeed: {:?}",
            res.error
        );
        let result = res.result.expect("result present");
        assert_eq!(result["written"], false);
        let step = result["step"].as_str().expect("step artifact");
        assert!(step.starts_with("ISO-10303-21;"), "STEP document");
        let dxf = result["dxf"].as_str().expect("dxf artifact");
        assert!(dxf.contains("SECTION"), "DXF sections");
        let idx = result["idx"].as_str().expect("idx artifact");
        assert!(idx.starts_with("*IDX6"), "IDX banner");
    }

    #[test]
    fn test_handle_mcp_place_component() {
        let req = McpRequest {
            id: Value::String("msg-1".to_string()),
            method: "tools/call".to_string(),
            params: json!({
                "name": "place_component",
                "arguments": {
                    "reference": "U1",
                    "x": 25.4,
                    "y": 50.8
                }
            }),
        };

        let res = McpServer::handle_request(&req, None, None);
        assert!(res.error.is_none());
        let result = res.result.expect("result present");
        assert_eq!(result["status"], "ok");
        assert_eq!(result["placed"]["reference"], "U1");
    }

    #[test]
    fn test_mcp_initialize_and_altium_catalog_search() {
        let mut ctx = McpContext::default();
        let init_req = McpRequest {
            id: Value::Number(1.into()),
            method: "initialize".to_string(),
            params: json!({}),
        };
        let init_res = McpServer::handle_request_with_context(&init_req, &mut ctx);
        assert!(init_res.error.is_none());
        assert_eq!(
            init_res.result.as_ref().unwrap()["serverInfo"]["name"],
            "oxide-eda-mcp"
        );

        let search_req = McpRequest {
            id: Value::Number(2.into()),
            method: "tools/call".to_string(),
            params: json!({
                "name": "altium_catalog_search",
                "arguments": { "query": "PCB:Undo", "limit": 5 }
            }),
        };
        let search_res = McpServer::handle_request_with_context(&search_req, &mut ctx);
        assert!(search_res.error.is_none());
        assert!(search_res.result.unwrap()["count"].as_u64().unwrap() >= 1);
    }
