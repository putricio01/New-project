/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/game.json`.
 */
export type Game = {
  "address": "3abFWCLDDyA2jHfnGLQUTX6W9jddXSMHt9jtyc6Xjfjc",
  "metadata": {
    "name": "game",
    "version": "0.1.0",
    "spec": "0.1.0"
  },
  "instructions": [
    {
      "name": "createGame",
      "discriminator": [
        124,
        69,
        75,
        66,
        184,
        220,
        72,
        206
      ],
      "accounts": [
        {
          "name": "player1",
          "writable": true,
          "signer": true
        },
        {
          "name": "authority"
        },
        {
          "name": "game",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  103,
                  97,
                  109,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "player1"
              },
              {
                "kind": "account",
                "path": "authority"
              },
              {
                "kind": "arg",
                "path": "matchId"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "game"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "entryAmount",
          "type": "u64"
        },
        {
          "name": "matchId",
          "type": "u64"
        }
      ]
    },
    {
      "name": "forceRefund",
      "discriminator": [
        127,
        173,
        30,
        92,
        164,
        123,
        109,
        177
      ],
      "accounts": [
        {
          "name": "game",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  103,
                  97,
                  109,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "game.player1",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.authority",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.match_id",
                "account": "game"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "game"
              }
            ]
          }
        },
        {
          "name": "player1",
          "writable": true,
          "relations": [
            "game"
          ]
        },
        {
          "name": "player2",
          "writable": true
        },
        {
          "name": "authority",
          "signer": true,
          "relations": [
            "game"
          ]
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "joinGame",
      "discriminator": [
        107,
        112,
        18,
        38,
        56,
        173,
        60,
        128
      ],
      "accounts": [
        {
          "name": "player2",
          "writable": true,
          "signer": true
        },
        {
          "name": "game",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  103,
                  97,
                  109,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "game.player1",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.authority",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.match_id",
                "account": "game"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "game"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "refund",
      "discriminator": [
        2,
        96,
        183,
        251,
        63,
        208,
        46,
        46
      ],
      "accounts": [
        {
          "name": "game",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  103,
                  97,
                  109,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "game.player1",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.authority",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.match_id",
                "account": "game"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "game"
              }
            ]
          }
        },
        {
          "name": "player1",
          "writable": true,
          "signer": true,
          "relations": [
            "game"
          ]
        },
        {
          "name": "player2",
          "writable": true
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "settleGame",
      "discriminator": [
        96,
        54,
        24,
        189,
        239,
        198,
        86,
        29
      ],
      "accounts": [
        {
          "name": "game",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  103,
                  97,
                  109,
                  101
                ]
              },
              {
                "kind": "account",
                "path": "game.player1",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.authority",
                "account": "game"
              },
              {
                "kind": "account",
                "path": "game.match_id",
                "account": "game"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "game"
              }
            ]
          }
        },
        {
          "name": "winner",
          "writable": true
        },
        {
          "name": "authority",
          "signer": true,
          "relations": [
            "game"
          ]
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "winner",
          "type": "pubkey"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "game",
      "discriminator": [
        27,
        90,
        166,
        125,
        74,
        100,
        121,
        18
      ]
    },
    {
      "name": "vault",
      "discriminator": [
        211,
        8,
        232,
        43,
        2,
        152,
        117,
        119
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "invalidEntryAmount",
      "msg": "Entry amount must be greater than zero."
    },
    {
      "code": 6001,
      "name": "missingBump",
      "msg": "Missing bump for PDA."
    },
    {
      "code": 6002,
      "name": "gameNotCreated",
      "msg": "Game is not in created state."
    },
    {
      "code": 6003,
      "name": "gameNotJoined",
      "msg": "Game is not in joined state."
    },
    {
      "code": 6004,
      "name": "samePlayer",
      "msg": "Player2 cannot be the same as player1."
    },
    {
      "code": 6005,
      "name": "joinWindowExpired",
      "msg": "Join window has expired."
    },
    {
      "code": 6006,
      "name": "joinStillOpen",
      "msg": "Join timeout has not elapsed yet."
    },
    {
      "code": 6007,
      "name": "settleWindowExpired",
      "msg": "Settle window has expired."
    },
    {
      "code": 6008,
      "name": "settleStillOpen",
      "msg": "Settle timeout has not elapsed yet."
    },
    {
      "code": 6009,
      "name": "invalidWinner",
      "msg": "Winner must be player1 or player2."
    },
    {
      "code": 6010,
      "name": "winnerAccountMismatch",
      "msg": "Winner account does not match winner pubkey."
    },
    {
      "code": 6011,
      "name": "player2MustSign",
      "msg": "Player2 must sign for refunds after join."
    },
    {
      "code": 6012,
      "name": "invalidPlayer2",
      "msg": "Player2 does not match game record."
    },
    {
      "code": 6013,
      "name": "alreadySettled",
      "msg": "Game already settled."
    },
    {
      "code": 6014,
      "name": "alreadyRefunded",
      "msg": "Game already refunded."
    },
    {
      "code": 6015,
      "name": "mathOverflow",
      "msg": "Arithmetic overflow."
    }
  ],
  "types": [
    {
      "name": "game",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "player1",
            "type": "pubkey"
          },
          {
            "name": "player2",
            "type": "pubkey"
          },
          {
            "name": "entryAmount",
            "type": "u64"
          },
          {
            "name": "authority",
            "type": "pubkey"
          },
          {
            "name": "matchId",
            "type": "u64"
          },
          {
            "name": "state",
            "type": {
              "defined": {
                "name": "gameState"
              }
            }
          },
          {
            "name": "createdAt",
            "type": "i64"
          },
          {
            "name": "joinedAt",
            "type": "i64"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "vaultBump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "gameState",
      "repr": {
        "kind": "rust"
      },
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "created"
          },
          {
            "name": "joined"
          },
          {
            "name": "settled"
          },
          {
            "name": "refunded"
          }
        ]
      }
    },
    {
      "name": "vault",
      "type": {
        "kind": "struct",
        "fields": []
      }
    }
  ]
};
