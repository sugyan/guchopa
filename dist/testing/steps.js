import { fixtures } from "./fixtures.js";
import { parseGrid } from "./text.js";
// src/testing/steps.ts
var R = 0;
var P = 1;
var at = (row, col) => ({
	row,
	col
});
var right = (row, col) => ({
	row,
	col,
	dir: "right"
});
var down = (row, col) => ({
	row,
	col,
	dir: "down"
});
var place = (row, col, hand) => ({
	kind: "place",
	cell: at(row, col),
	hand
});
var implies = (round, action, reason) => ({
	round,
	action,
	reason
});
/** The sample steps by name: at least one for every kind of reason, witness and contradiction. */
var sampleSteps = {
	pair: {
		name: "pair",
		fixture: fixtures.easy6,
		cells: parseGrid("...... / .R.... / ...PP. / ...... / .R...P / P....."),
		step: {
			technique: "pair",
			actions: [place(2, 2, R), place(2, 5, R)],
			reason: {
				kind: "pair",
				line: { row: 2 },
				cells: [at(2, 3), at(2, 4)],
				hand: P
			}
		}
	},
	sandwich: {
		name: "sandwich",
		fixture: fixtures.medium6,
		cells: parseGrid("PRRP.. / .P.... / .P...P / .RP..R / .P.... / RRPPR."),
		step: {
			technique: "sandwich",
			actions: [place(4, 2, R)],
			reason: {
				kind: "sandwich",
				line: { col: 2 },
				cells: [at(3, 2), at(5, 2)],
				hand: P
			}
		}
	},
	sign: {
		name: "sign",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / ...... / .....R / .P.... / R..P.."),
		step: {
			technique: "sign",
			actions: [place(3, 1, R)],
			reason: {
				kind: "sign",
				edge: down(3, 1),
				sign: "differ",
				from: at(4, 1),
				hand: P
			}
		}
	},
	signSame: {
		name: "sign, same",
		fixture: fixtures.easy6,
		cells: parseGrid("..PR.. / PRRP.. / ..RPPR / ..PR.. / .R...P / P....."),
		step: {
			technique: "sign",
			actions: [place(3, 1, P)],
			reason: {
				kind: "sign",
				edge: right(3, 1),
				sign: "same",
				from: at(3, 2),
				hand: P
			}
		}
	},
	quotaFull: {
		name: "quota-full",
		fixture: fixtures.easy4,
		cells: parseGrid("RRP. / PR.. / RP.. / P..."),
		step: {
			technique: "quota-full",
			actions: [place(0, 3, P)],
			reason: {
				kind: "quota-full",
				line: { row: 0 },
				hand: R,
				cells: [at(0, 0), at(0, 1)]
			}
		}
	},
	equalPairCapped: {
		name: "equal-pair-capped",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / .....P / .RP..R / .P.... / R..P.."),
		step: {
			technique: "equal-pair-capped",
			actions: [place(1, 1, P), place(2, 1, P)],
			reason: {
				kind: "equal-pair-capped",
				line: { col: 1 },
				edge: down(1, 1),
				cap: at(3, 1),
				hand: R
			}
		}
	},
	equalPairQuota: {
		name: "equal-pair-quota",
		fixture: fixtures.easy8,
		cells: parseGrid(".....RR. / .P...... / ......P. / ..PR.RP. / PP...... / ....P... / .R...... / .PP.P..."),
		step: {
			technique: "equal-pair-quota",
			actions: [place(2, 1, R), place(3, 1, R)],
			reason: {
				kind: "equal-pair-quota",
				line: { col: 1 },
				edge: down(2, 1),
				hand: P,
				cells: [
					at(1, 1),
					at(4, 1),
					at(7, 1)
				]
			}
		}
	},
	crossPairCount: {
		name: "cross-pair-count",
		fixture: fixtures.medium6,
		cells: parseGrid("PRRP.. / .P.... / .P...P / .RP..R / .PR.P. / RRPPRP"),
		step: {
			technique: "cross-pair-count",
			actions: [place(2, 0, R), place(2, 4, R)],
			reason: {
				kind: "cross-pair-count",
				line: { row: 2 },
				pairs: [right(2, 2)],
				hand: P,
				cells: [at(2, 1), at(2, 5)]
			}
		}
	},
	lastOne: {
		name: "last-one",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / .P.... / .....R / .P.... / R..P.."),
		step: {
			technique: "last-one",
			actions: [
				place(0, 1, R),
				place(1, 1, P),
				place(3, 1, R),
				place(5, 1, R)
			],
			reason: {
				kind: "last-one",
				line: { col: 1 },
				hand: P,
				cells: [at(2, 1), at(4, 1)],
				blocked: [
					{
						cell: at(0, 1),
						witness: {
							kind: "sign",
							edge: down(1, 1)
						}
					},
					{
						cell: at(3, 1),
						witness: {
							kind: "triple",
							cells: [
								at(2, 1),
								at(3, 1),
								at(4, 1)
							],
							hand: P
						}
					},
					{
						cell: at(5, 1),
						witness: {
							kind: "sign",
							edge: down(1, 1)
						}
					}
				],
				free: [at(1, 1)]
			}
		}
	},
	lastOneOpen: {
		name: "last-one, open",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
		step: {
			technique: "last-one",
			actions: [place(3, 0, P), place(3, 2, P)],
			reason: {
				kind: "last-one",
				line: { row: 3 },
				hand: R,
				cells: [at(3, 1), at(3, 5)],
				blocked: [{
					cell: at(3, 0),
					witness: {
						kind: "triple",
						cells: [
							at(3, 2),
							at(3, 3),
							at(3, 4)
						],
						hand: P
					}
				}, {
					cell: at(3, 2),
					witness: {
						kind: "sign",
						edge: right(3, 1)
					}
				}],
				free: [at(3, 3), at(3, 4)]
			}
		}
	},
	lastPair: {
		name: "last-pair",
		fixture: fixtures.lastPair6,
		cells: parseGrid("...P.. / .....R / ...... / .R.... / ....PR / ......"),
		step: {
			technique: "last-pair",
			actions: [place(4, 0, P), place(4, 1, P)],
			reason: {
				kind: "last-pair",
				line: { row: 4 },
				edge: right(4, 0),
				hand: R,
				cells: [at(4, 5)],
				witness: {
					kind: "triple",
					cells: [
						at(4, 2),
						at(4, 3),
						at(4, 4)
					],
					hand: P
				}
			}
		}
	},
	lastPairColumn: {
		name: "last-pair, column",
		fixture: fixtures.lastPair6,
		cells: parseGrid("...P.. / .....R / ...... / .R.... / ...... / ......"),
		step: {
			technique: "last-pair",
			actions: [place(4, 3, R), place(5, 3, R)],
			reason: {
				kind: "last-pair",
				line: { col: 3 },
				edge: down(4, 3),
				hand: P,
				cells: [at(0, 3)],
				witness: {
					kind: "triple",
					cells: [
						at(1, 3),
						at(2, 3),
						at(3, 3)
					],
					hand: R
				}
			}
		}
	},
	lastPairSign: {
		name: "last-pair, sign",
		fixture: fixtures.lastPair6,
		cells: parseGrid("...P.. / .....R / ...... / .R.... / ...... / ......"),
		step: {
			technique: "last-pair",
			actions: [place(1, 1, P), place(1, 2, P)],
			reason: {
				kind: "last-pair",
				line: { row: 1 },
				edge: right(1, 1),
				hand: R,
				cells: [at(1, 5)],
				witness: {
					kind: "sign",
					edge: right(1, 3)
				}
			}
		}
	},
	groupCount: {
		name: "group-count",
		fixture: fixtures.groupCount8,
		cells: parseGrid("......R. / P....... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P...."),
		step: {
			technique: "group-count",
			actions: [place(2, 3, R)],
			reason: {
				kind: "group-count",
				line: { col: 3 },
				hand: P,
				cells: [at(3, 3), at(7, 3)],
				pairs: [down(0, 3)],
				capped: [{
					cells: [at(5, 3), at(6, 3)],
					cap: at(4, 3)
				}],
				triples: []
			}
		}
	},
	groupCountTriple: {
		name: "group-count, triple",
		fixture: fixtures.groupCount8,
		cells: parseGrid("......R. / P..P.... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P...."),
		step: {
			technique: "group-count",
			actions: [place(1, 7, R)],
			reason: {
				kind: "group-count",
				line: { row: 1 },
				hand: P,
				cells: [at(1, 0), at(1, 3)],
				pairs: [right(1, 1)],
				capped: [],
				triples: [[
					at(1, 4),
					at(1, 5),
					at(1, 6)
				]]
			}
		}
	},
	groupCountSharedCap: {
		name: "group-count, shared cap",
		fixture: fixtures.groupCount8,
		cells: parseGrid("......R. / P....... / ..P....P / ..RP.... / P..R..P. / P.R...R. / ....R.R. / ...P...."),
		step: {
			technique: "group-count",
			actions: [place(4, 7, R)],
			reason: {
				kind: "group-count",
				line: { row: 4 },
				hand: P,
				cells: [at(4, 0), at(4, 6)],
				pairs: [],
				capped: [{
					cells: [at(4, 1), at(4, 2)],
					cap: at(4, 3)
				}, {
					cells: [at(4, 4), at(4, 5)],
					cap: at(4, 3)
				}],
				triples: []
			}
		}
	},
	groupCountAdjacent: {
		name: "group-count, side by side",
		fixture: fixtures.easy10,
		cells: parseGrid(`
    PR....RPP. / ...R.....P / ..R....PRP / .R........ / ...R...R.. /
    .R....R..P / ...R..P.R. / ..PR...... / ...PP..... / ...RP.....
  `),
		step: {
			technique: "group-count",
			actions: [place(0, 9, R)],
			reason: {
				kind: "group-count",
				line: { row: 0 },
				hand: P,
				cells: [
					at(0, 0),
					at(0, 7),
					at(0, 8)
				],
				pairs: [],
				capped: [{
					cells: [at(0, 2), at(0, 3)],
					cap: at(0, 1)
				}, {
					cells: [at(0, 4), at(0, 5)],
					cap: at(0, 6)
				}],
				triples: []
			}
		}
	},
	balancedBlock: {
		name: "balanced-block",
		fixture: fixtures.easy10,
		cells: parseGrid(`
    .......PP. / ...R.....P / ..R....PRP / .R........ / ...R...R.. /
    .R....R..P / ...R..P.R. / ..PR...... / ...PP..... / ...RP.....
  `),
		step: {
			technique: "balanced-block",
			actions: [place(0, 4, R), place(1, 4, R)],
			reason: {
				kind: "balanced-block",
				line: { col: 4 },
				blocks: [down(3, 4)],
				pairs: [down(6, 4)],
				hand: P,
				cells: [at(8, 4), at(9, 4)]
			}
		}
	},
	lineEnumeration: {
		name: "line-enumeration",
		fixture: fixtures.easy8,
		cells: parseGrid(".....RR. / ........ / ......P. / ..PR.RP. / PP...... / ....P... / .R..R... / ..P.P..."),
		step: {
			technique: "line-enumeration",
			actions: [
				place(6, 0, P),
				place(6, 2, R),
				place(6, 3, P)
			],
			reason: {
				kind: "line-enumeration",
				line: { row: 6 },
				total: 3,
				completions: [
					[
						P,
						R,
						R,
						P,
						R,
						R,
						P,
						P
					],
					[
						P,
						R,
						R,
						P,
						R,
						P,
						R,
						P
					],
					[
						P,
						R,
						R,
						P,
						R,
						P,
						P,
						R
					]
				]
			}
		}
	},
	whatIfConflict: {
		name: "what-if, conflict",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
		step: {
			technique: "what-if-short",
			actions: [place(1, 1, P)],
			reason: {
				kind: "what-if",
				cell: at(1, 1),
				assumed: R,
				chain: [implies(1, place(2, 1, P), {
					kind: "sandwich",
					line: { col: 1 },
					cells: [at(1, 1), at(3, 1)],
					hand: R
				}), implies(1, place(2, 1, R), {
					kind: "sign",
					edge: down(1, 1),
					sign: "same",
					from: at(1, 1),
					hand: R
				})],
				contradiction: {
					kind: "conflict",
					cell: at(2, 1)
				}
			}
		}
	},
	whatIfTriple: {
		name: "what-if, triple",
		fixture: fixtures.medium6,
		cells: parseGrid("..R... / ...... / ...... / .R...R / .P.... / R..P.."),
		step: {
			technique: "what-if-short",
			actions: [place(3, 0, P)],
			reason: {
				kind: "what-if",
				cell: at(3, 0),
				assumed: R,
				chain: [implies(1, place(3, 2, P), {
					kind: "pair",
					line: { row: 3 },
					cells: [at(3, 0), at(3, 1)],
					hand: R
				}), ...[3, 4].map((col) => implies(1, place(3, col, P), {
					kind: "quota-full",
					line: { row: 3 },
					hand: R,
					cells: [
						at(3, 0),
						at(3, 1),
						at(3, 5)
					]
				}))],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "triple",
						line: { row: 3 },
						start: 2,
						hand: P
					}
				}
			}
		}
	},
	whatIfQuota: {
		name: "what-if, quota",
		fixture: fixtures.easy6,
		cells: parseGrid("...R.P / .R.... / ...PP. / ...... / .R...P / P....."),
		step: {
			technique: "what-if-short",
			actions: [place(0, 2, P)],
			reason: {
				kind: "what-if",
				cell: at(0, 2),
				assumed: R,
				chain: [...[1, 4].map((col) => implies(1, place(0, col, P), {
					kind: "pair",
					line: { row: 0 },
					cells: [at(0, 2), at(0, 3)],
					hand: R
				})), implies(1, place(0, 0, P), {
					kind: "equal-pair-capped",
					line: { row: 0 },
					edge: right(0, 0),
					cap: at(0, 2),
					hand: R
				})],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "quota",
						line: { row: 0 },
						hand: P,
						count: 4
					}
				}
			}
		}
	},
	whatIfSign: {
		name: "what-if, sign",
		fixture: fixtures.easy6,
		cells: parseGrid("...... / .R.... / ...PP. / ...... / .R...P / P.R..R"),
		step: {
			technique: "what-if-short",
			actions: [place(5, 1, P)],
			reason: {
				kind: "what-if",
				cell: at(5, 1),
				assumed: R,
				chain: [implies(1, place(5, 3, P), {
					kind: "pair",
					line: { row: 5 },
					cells: [at(5, 1), at(5, 2)],
					hand: R
				}), implies(1, place(5, 4, P), {
					kind: "quota-full",
					line: { row: 5 },
					hand: R,
					cells: [
						at(5, 1),
						at(5, 2),
						at(5, 5)
					]
				})],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "sign",
						edge: right(5, 3)
					}
				}
			}
		}
	},
	whatIfLastPair: {
		name: "what-if, last pair",
		fixture: fixtures.lastPair6,
		cells: parseGrid("...P.. / R....R / ...... / .R.... / ...... / ......"),
		step: {
			technique: "what-if-short",
			actions: [place(0, 0, R)],
			reason: {
				kind: "what-if",
				cell: at(0, 0),
				assumed: P,
				chain: [...[4, 5].map((row) => implies(1, place(row, 0, R), {
					kind: "last-pair",
					line: { col: 0 },
					edge: down(4, 0),
					hand: P,
					cells: [at(0, 0)],
					witness: {
						kind: "triple",
						cells: [
							at(1, 0),
							at(2, 0),
							at(3, 0)
						],
						hand: R
					}
				})), ...[4, 5].map((row) => implies(2, place(row, 1, R), {
					kind: "sign",
					edge: right(row, 0),
					sign: "same",
					from: at(row, 0),
					hand: R
				}))],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "triple",
						line: { col: 1 },
						start: 3,
						hand: R
					}
				}
			}
		}
	},
	whatIfLastOne: {
		name: "what-if, last one",
		fixture: fixtures.easy6,
		cells: parseGrid("...... / .R..R. / ...PP. / R..... / .R...P / P.R..."),
		step: {
			technique: "what-if-short",
			actions: [place(3, 4, P)],
			reason: {
				kind: "what-if",
				cell: at(3, 4),
				assumed: R,
				chain: [
					...[4, 5].map((row) => implies(1, place(row, 4, P), {
						kind: "equal-pair-capped",
						line: { col: 4 },
						edge: down(4, 4),
						cap: at(3, 4),
						hand: R
					})),
					implies(1, place(3, 3, R), {
						kind: "last-one",
						line: { row: 3 },
						hand: R,
						cells: [at(3, 0), at(3, 4)],
						blocked: [
							{
								cell: at(3, 1),
								witness: {
									kind: "sign",
									edge: right(3, 1)
								}
							},
							{
								cell: at(3, 2),
								witness: {
									kind: "sign",
									edge: right(3, 1)
								}
							},
							{
								cell: at(3, 5),
								witness: {
									kind: "triple",
									cells: [
										at(3, 1),
										at(3, 2),
										at(3, 3)
									],
									hand: P
								}
							}
						],
						free: [at(3, 3)]
					}),
					implies(2, place(4, 3, R), {
						kind: "pair",
						line: { row: 4 },
						cells: [at(4, 4), at(4, 5)],
						hand: P
					}),
					implies(2, place(5, 3, R), {
						kind: "sign",
						edge: right(5, 3),
						sign: "differ",
						from: at(5, 4),
						hand: P
					})
				],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "triple",
						line: { col: 3 },
						start: 3,
						hand: R
					}
				}
			}
		}
	},
	whatIfNoRoom: {
		name: "what-if, no cell for the last one",
		fixture: fixtures.master6,
		cells: parseGrid("...... / ...... / ....P. / ...... / .P.... / ......"),
		step: {
			technique: "what-if-short",
			actions: [place(0, 5, P)],
			reason: {
				kind: "what-if",
				cell: at(0, 5),
				assumed: R,
				chain: [
					...[1, 2].map((row) => implies(1, place(row, 5, P), {
						kind: "equal-pair-capped",
						line: { col: 5 },
						edge: down(1, 5),
						cap: at(0, 5),
						hand: R
					})),
					implies(2, place(2, 0, R), {
						kind: "last-one",
						line: { row: 2 },
						hand: P,
						cells: [at(2, 4), at(2, 5)],
						blocked: [{
							cell: at(2, 0),
							witness: {
								kind: "triple",
								cells: [
									at(2, 1),
									at(2, 2),
									at(2, 3)
								],
								hand: R
							}
						}, {
							cell: at(2, 3),
							witness: {
								kind: "triple",
								cells: [
									at(2, 0),
									at(2, 1),
									at(2, 2)
								],
								hand: R
							}
						}],
						free: [at(2, 1), at(2, 2)]
					}),
					implies(2, place(1, 0, R), {
						kind: "last-pair",
						line: { row: 1 },
						edge: right(1, 0),
						hand: P,
						cells: [at(1, 5)],
						witness: {
							kind: "triple",
							cells: [
								at(1, 2),
								at(1, 3),
								at(1, 4)
							],
							hand: R
						}
					}),
					...[
						3,
						4,
						5
					].map((row) => implies(3, place(row, 0, P), {
						kind: "last-one",
						line: { col: 0 },
						hand: R,
						cells: [at(1, 0), at(2, 0)],
						blocked: [
							{
								cell: at(0, 0),
								witness: {
									kind: "triple",
									cells: [
										at(0, 0),
										at(1, 0),
										at(2, 0)
									],
									hand: R
								}
							},
							{
								cell: at(3, 0),
								witness: {
									kind: "triple",
									cells: [
										at(1, 0),
										at(2, 0),
										at(3, 0)
									],
									hand: R
								}
							},
							{
								cell: at(4, 0),
								witness: {
									kind: "sign",
									edge: down(0, 0)
								}
							},
							{
								cell: at(5, 0),
								witness: {
									kind: "sign",
									edge: down(0, 0)
								}
							}
						],
						free: []
					}))
				],
				contradiction: {
					kind: "rule",
					violation: {
						kind: "triple",
						line: { col: 0 },
						start: 3,
						hand: P
					}
				}
			}
		}
	},
	whatIfBeyond: {
		name: "what-if, longer than rated",
		fixture: fixtures.master6,
		cells: parseGrid("...... / ...... / ...... / ..P... / .P.... / ......"),
		step: {
			technique: "what-if-long",
			actions: [place(0, 0, P)],
			reason: {
				kind: "what-if",
				cell: at(0, 0),
				assumed: R,
				chain: [
					implies(1, place(1, 0, R), {
						kind: "sign",
						edge: down(0, 0),
						sign: "same",
						from: at(0, 0),
						hand: R
					}),
					implies(2, place(1, 1, R), {
						kind: "sign",
						edge: right(1, 0),
						sign: "same",
						from: at(1, 0),
						hand: R
					}),
					...[2, 5].map((row) => implies(2, place(row, 0, P), {
						kind: "last-one",
						line: { col: 0 },
						hand: R,
						cells: [at(0, 0), at(1, 0)],
						blocked: [{
							cell: at(2, 0),
							witness: {
								kind: "triple",
								cells: [
									at(0, 0),
									at(1, 0),
									at(2, 0)
								],
								hand: R
							}
						}, {
							cell: at(5, 0),
							witness: {
								kind: "triple",
								cells: [
									at(2, 0),
									at(3, 0),
									at(4, 0)
								],
								hand: P
							}
						}],
						free: [at(3, 0), at(4, 0)]
					})),
					...[2, 5].map((col) => implies(3, place(1, col, P), {
						kind: "last-one",
						line: { row: 1 },
						hand: R,
						cells: [at(1, 0), at(1, 1)],
						blocked: [
							{
								cell: at(1, 2),
								witness: {
									kind: "triple",
									cells: [
										at(1, 0),
										at(1, 1),
										at(1, 2)
									],
									hand: R
								}
							},
							{
								cell: at(1, 3),
								witness: {
									kind: "sign",
									edge: right(1, 4)
								}
							},
							{
								cell: at(1, 5),
								witness: {
									kind: "triple",
									cells: [
										at(1, 2),
										at(1, 3),
										at(1, 4)
									],
									hand: P
								}
							}
						],
						free: [at(1, 4)]
					})),
					implies(3, place(5, 5, R), {
						kind: "last-pair",
						line: { row: 5 },
						edge: right(5, 4),
						hand: P,
						cells: [at(5, 0)],
						witness: {
							kind: "triple",
							cells: [
								at(5, 1),
								at(5, 2),
								at(5, 3)
							],
							hand: R
						}
					}),
					implies(4, place(2, 2, R), {
						kind: "sandwich",
						line: { col: 2 },
						cells: [at(1, 2), at(3, 2)],
						hand: P
					}),
					implies(4, place(2, 5, P), {
						kind: "sign",
						edge: down(1, 5),
						sign: "same",
						from: at(1, 5),
						hand: P
					}),
					implies(5, place(2, 1, R), {
						kind: "last-one",
						line: { row: 2 },
						hand: P,
						cells: [at(2, 0), at(2, 5)],
						blocked: [{
							cell: at(2, 1),
							witness: {
								kind: "triple",
								cells: [
									at(2, 2),
									at(2, 3),
									at(2, 4)
								],
								hand: R
							}
						}, {
							cell: at(2, 4),
							witness: {
								kind: "triple",
								cells: [
									at(2, 1),
									at(2, 2),
									at(2, 3)
								],
								hand: R
							}
						}],
						free: [at(2, 3)]
					}),
					implies(5, place(4, 5, P), {
						kind: "last-one",
						line: { col: 5 },
						hand: P,
						cells: [at(1, 5), at(2, 5)],
						blocked: [{
							cell: at(0, 5),
							witness: {
								kind: "triple",
								cells: [
									at(0, 5),
									at(1, 5),
									at(2, 5)
								],
								hand: P
							}
						}, {
							cell: at(3, 5),
							witness: {
								kind: "triple",
								cells: [
									at(1, 5),
									at(2, 5),
									at(3, 5)
								],
								hand: P
							}
						}],
						free: [at(4, 5)]
					}),
					implies(6, place(3, 1, P), {
						kind: "pair",
						line: { col: 1 },
						cells: [at(1, 1), at(2, 1)],
						hand: R
					}),
					implies(6, place(4, 0, R), {
						kind: "last-one",
						line: { row: 4 },
						hand: P,
						cells: [at(4, 1), at(4, 5)],
						blocked: [{
							cell: at(4, 0),
							witness: {
								kind: "triple",
								cells: [
									at(4, 2),
									at(4, 3),
									at(4, 4)
								],
								hand: R
							}
						}],
						free: [
							at(4, 2),
							at(4, 3),
							at(4, 4)
						]
					}),
					implies(7, place(3, 0, R), {
						kind: "pair",
						line: { row: 3 },
						cells: [at(3, 1), at(3, 2)],
						hand: P
					}),
					implies(7, place(3, 0, P), {
						kind: "quota-full",
						line: { col: 0 },
						hand: R,
						cells: [
							at(0, 0),
							at(1, 0),
							at(4, 0)
						]
					})
				],
				contradiction: {
					kind: "conflict",
					cell: at(3, 0)
				}
			}
		}
	}
};
/** The sample steps as a list, cheapest technique first. */
var allSampleSteps = Object.values(sampleSteps);
/**
* The puzzle that starts on the board of a sample: the fixture with the
* entries of the sample as further givens. It has the solution of the
* fixture and no other, because it only adds clues.
*/
function samplePuzzle(sample) {
	return {
		...sample.fixture.puzzle,
		givens: sample.cells.map((row) => [...row])
	};
}
export { allSampleSteps, samplePuzzle, sampleSteps };
