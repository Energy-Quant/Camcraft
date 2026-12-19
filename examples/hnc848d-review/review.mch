{
  "general": {
    "model": "IRONMAC IMU-5X-400 PRO / HNC-848-D [PREVIEW]",
    "vendor": "Camcraft",
    "kind": "mill",
    "description": "EXAMPLE: offline XYZAC review only. Nominal travel and pivot based on the KAMI PRO catalogue. No verified controller, calibration, geometry, PLC, home or park."
  },
  "kinematics": {
    "default": {
      "units": {
        "length": "mm",
        "angle": "degrees"
      },
      "parts": [
        {
          "id": "base",
          "type": "table",
          "name": "table",
          "parts": [
            {
              "id": "a_axis",
              "type": "rotary",
              "name": "A",
              "axis": [
                1,
                0,
                0
              ],
              "sign_convention": "tool_rh",
              "pivot": [
                0,
                0,
                80
              ],
              "travel": {
                "min": -120,
                "max": 120
              },
              "rollover": false,
              "parts": [
                {
                  "id": "c_axis",
                  "type": "rotary",
                  "name": "C",
                  "axis": [
                    0,
                    0,
                    1
                  ],
                  "sign_convention": "tool_rh",
                  "offset": [
                    0,
                    0,
                    -80
                  ],
                  "rollover": true
                }
              ]
            },
            {
              "id": "y_axis",
              "name": "Y",
              "type": "linear",
              "travel": {
                "min": -440,
                "max": 440
              },
              "stroke": 440,
              "parts": [
                {
                  "id": "x_axis",
                  "name": "X",
                  "type": "linear",
                  "travel": {
                    "min": -450,
                    "max": 450
                  },
                  "stroke": 450,
                  "parts": [
                    {
                      "id": "z_axis",
                      "name": "Z",
                      "type": "linear",
                      "travel": {
                        "min": -450,
                        "max": 450
                      },
                      "stroke": 450,
                      "parts": [
                        {
                          "id": "head",
                          "name": "head",
                          "type": "head",
                          "spindle": {
                            "max_speed": 20000,
                            "power": 20
                          },
                          "tool_station": {
                            "max_tool_length": 250,
                            "max_tool_diameter": 60,
                            "coolants": [
                              {
                                "name": "Flood",
                                "mCode": "M8"
                              }
                            ]
                          }
                        }
                      ]
                    }
                  ]
                }
              ]
            }
          ]
        }
      ]
    }
  },
  "controller": {
    "rtcp": true,
    "synced_configuration": {
      "parts": {
        "X": {
          "coordinate": 0,
          "max_normal_speed": 32000,
          "max_rapid_speed": 32000
        },
        "Y": {
          "coordinate": 1,
          "max_normal_speed": 32000,
          "max_rapid_speed": 32000
        },
        "Z": {
          "coordinate": 2,
          "max_normal_speed": 32000,
          "max_rapid_speed": 32000
        },
        "A": {
          "coordinate": 3,
          "max_rapid_speed": 36000
        },
        "C": {
          "coordinate": 4,
          "max_rapid_speed": 72000
        }
      }
    }
  },
  "tooling": {
    "number_of_tools": 20,
    "spindle_mount": "HSK-A63"
  }
}
