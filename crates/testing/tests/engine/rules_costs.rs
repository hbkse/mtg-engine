//! Costs (rule 118) and the symbols in them (rule 107): the untap symbol
//! {Q} (107.6, Order of Whiteclay), unpayable costs (118.6) and "you may
//! search ... if you do" (118.12b, Elfhame Sanctuary), additional costs
//! with a choice (118.8: discard, life or sacrifice, or pay mana).

use crate::cards;

use crate::common::*;

use crate::cards::ids::*;

use mtg_engine::event::GameEvent;

use mtg_engine::*;

fn whiteclay(tapped: bool) -> GameState {
    let scenario = Scenario::new()
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[BEAR_CUB]);
    let scenario = if tapped {
        scenario.battlefield_tapped(P0, &[ORDER_OF_WHITECLAY])
    } else {
        scenario.battlefield(P0, &[ORDER_OF_WHITECLAY])
    };
    scenario.build()
}

/// Rules 602.2b / 118.3: "{T}, Tap an untapped creature you control": {T}
/// taps the source, so it can't be the creature tapped for the other cost.
#[test]
fn a_permanent_tapped_for_t_cant_pay_another_tap_cost() {
    let drummer =
        CardDefinition::creature(OracleId::new("test-drummer"), "Drummer", "{1}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::tap_matching(ObjectFilter::creature().you_control().tapped(false), 1),
                ],
                vec![],
                Effect::gain_life(1),
            ));
    let s = Scenario::new()
        .permanent(P0, drummer)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let drummer = s.find_on_battlefield_named(P0, "Drummer").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let tapping = |id| Payment {
        additional: vec![AdditionalCost::Tap(vec![id])],
        ..Payment::default()
    };
    assert!(activate(&s, P0, drummer, 0, vec![], tapping(drummer)).is_err());
    let s = resolve_top(&activate(&s, P0, drummer, 0, vec![], tapping(bear)).unwrap());
    assert_eq!(s.player(P0).life, 21);
}

/// Rules 118.3 / 601.2h: costs can be paid in any order, so a creature
/// tapped for one can be sacrificed for another; but one that two costs
/// would each move pays for only one of them.
#[test]
fn rule_118_3_an_object_cant_leave_twice_to_pay_two_costs() {
    let creature = || ObjectFilter::creature().you_control();
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Altar", "{1}")
        .with_ability(Ability::activated(
            vec![
                Cost::SacrificeMatching(creature()),
                Cost::ExileMatching(creature()),
            ],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![
                Cost::SacrificeMatching(creature()),
                Cost::tap_matching(creature().tapped(false), 1),
            ],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P0, altar)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Altar").unwrap();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let paying = |additional| Payment {
        additional,
        ..Payment::default()
    };
    let both = |a, b| paying(vec![AdditionalCost::Sacrifice(a), AdditionalCost::Exile(b)]);
    assert!(activate(&s, P0, altar, 0, vec![], both(bears[0], bears[0])).is_err());
    let after = activate(&s, P0, altar, 0, vec![], both(bears[0], bears[1])).unwrap();
    assert_eq!(after.player(P0).graveyard.len(), 1);
    assert_eq!(after.exile.len(), 1);

    let tapped_first = paying(vec![
        AdditionalCost::Sacrifice(bears[0]),
        AdditionalCost::Tap(vec![bears[0]]),
    ]);
    let after = activate(&s, P0, altar, 1, vec![], tapped_first).unwrap();
    assert!(
        after
            .history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Tapped { object, .. } if *object == bears[0])),
        "it was tapped, then sacrificed"
    );
}

/// Rules 601.2f / 611.2f / 702.41a: "the next instant spell you cast this
/// turn has affinity for artifacts" reduces that spell's total cost, as
/// it's determined.
#[test]
fn a_next_spell_ability_reduces_its_cost() {
    let workshop = CardDefinition::artifact(OracleId::new("test-workshop"), "Workshop", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell().with_type(CardType::Instant),
                ability: Box::new(Ability::Affinity(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )),
            },
        ));
    let zap = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0));
    let s = Scenario::new()
        .permanent(P0, workshop)
        .card_in_hand(P0, zap)
        .mana(P0, ManaType::Red, 1)
        .build();
    let workshop = s.find_on_battlefield_named(P0, "Workshop").unwrap();
    let zap = s.find_in_hand_named(P0, "Zap").unwrap();
    assert!(cast_from(&s, P0, zap, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, workshop, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(
        &cast_from(&s, P0, zap, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
}

/// Rule 702.41a: "affinity for [text]" means "this spell costs {1} less to
/// cast for each [text] you control" — the opponent's don't count, however
/// the filter is written.
#[test]
fn affinity_counts_only_permanents_you_control() {
    let golem = CardDefinition::creature(
        OracleId::new("test-golem"),
        "Golem",
        "{4}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ));
    let position = |p: PlayerId| {
        Scenario::new()
            .card_in_hand(P0, golem.clone())
            .battlefield(p, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE])
            .mana(P0, ManaType::Colorless, 2)
            .build()
    };
    let s = position(P1);
    let golem_id = s.find_in_hand_named(P0, "Golem").unwrap();
    assert!(cast_from(&s, P0, golem_id, vec![], Payment::from_pool()).is_err());
    let s = position(P0);
    let golem_id = s.find_in_hand_named(P0, "Golem").unwrap();
    assert!(cast_from(&s, P0, golem_id, vec![], Payment::from_pool()).is_ok());
}

/// A "{0}: the next sorcery spell you cast this turn has [keyword]" artifact,
/// and a {3}{U} sorcery that draws a card.
fn next_sorcery_with(keyword: Keyword) -> (CardDefinition, CardDefinition) {
    let granter = CardDefinition::artifact(OracleId::new("test-granter"), "Granter", "{3}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell().with_type(CardType::Sorcery),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        ));
    let study = CardDefinition::sorcery(OracleId::new("test-study"), "Study", "{3}{U}")
        .spell(vec![], Effect::draw(1));
    (granter, study)
}

/// Rules 611.2f / 601.2f / 702.51a / 702.126a / 702.66a: convoke, improvise
/// and delve a "next spell" effect gives the spell pay part of its total
/// cost; without the effect the same payment is refused.
#[test]
fn a_next_spell_cost_keyword_pays_part_of_its_cost() {
    for keyword in [Keyword::Convoke, Keyword::Improvise, Keyword::Delve] {
        let (granter, study) = next_sorcery_with(keyword);
        let s = Scenario::new()
            .permanent(P0, granter)
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .battlefield(P0, &[ORNITHOPTER, ORNITHOPTER, ORNITHOPTER])
            .graveyard(P0, &[FOREST, FOREST, FOREST])
            .library(P0, &[SWAMP])
            .card_in_hand(P0, study)
            .mana(P0, ManaType::Blue, 1)
            .build();
        let granter = s.find_on_battlefield_named(P0, "Granter").unwrap();
        let study = s.find_in_hand_named(P0, "Study").unwrap();
        let named = match keyword {
            Keyword::Convoke => AdditionalCost::Convoke(s.find_all_on_battlefield(P0, &BEAR_CUB)),
            Keyword::Improvise => {
                AdditionalCost::Improvise(s.find_all_on_battlefield(P0, &ORNITHOPTER))
            }
            _ => AdditionalCost::Delve(s.player(P0).graveyard.clone()),
        };
        let pay = Payment {
            additional: vec![named],
            ..Payment::from_pool()
        };
        assert!(
            cast_from(&s, P0, study, vec![], pay.clone()).is_err(),
            "{keyword:?}: the sorcery doesn't have it before the effect"
        );
        let s = resolve_top(&activate(&s, P0, granter, 0, vec![], Payment::default()).unwrap());
        let info = queries::cast_info(&s, study, false).unwrap();
        let kind = match keyword {
            Keyword::Convoke => queries::CostChoiceKind::Convoke,
            Keyword::Improvise => queries::CostChoiceKind::Improvise,
            _ => queries::CostChoiceKind::Delve,
        };
        assert!(
            info.costs.iter().any(|c| c.kind == kind),
            "{keyword:?}: cast_info offers it"
        );
        let s = resolve_top(&cast_from(&s, P0, study, vec![], pay).unwrap());
        assert_eq!(s.player(P0).hand.len(), 1, "{keyword:?}: drew a card");
        assert_eq!(s.player(P0).mana_pool.total(), 0);
    }
}

#[test]
fn the_untap_symbol_untaps_the_permanent_as_a_cost() {
    let s = whiteclay(true);
    let order = s.find_on_battlefield(P0, &ORDER_OF_WHITECLAY).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);

    let next = activate(
        &s,
        P0,
        order,
        0,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    )
    .unwrap();

    assert!(!next.object(order).unwrap().tapped, "{{Q}} untapped it");
    assert_eq!(next.stack.len(), 1);
    let next = resolve_top(&next);
    assert!(next.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn an_untapped_permanent_cant_pay_the_untap_symbol() {
    // Rule 107.6: a permanent that's already untapped can't be untapped
    // again to pay the cost.
    let s = whiteclay(false);
    let order = s.find_on_battlefield(P0, &ORDER_OF_WHITECLAY).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);

    let err = activate(
        &s,
        P0,
        order,
        0,
        vec![Target::Object(bear)],
        Payment::tap(&plains),
    )
    .unwrap_err();

    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

#[test]
fn a_card_with_no_mana_cost_cant_be_cast_by_paying_it() {
    // Rule 118.6: no mana cost is an unpayable cost, not a free one. (An
    // ad-hoc card: every such real card needs a mechanic like suspend.)
    let mut card = CardDefinition::sorcery(OracleId::new("no-mana-cost"), "No Cost", "{0}")
        .spell(vec![], Effect::draw(1));
    card.mana_cost = None;
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .library(P0, &[FOREST])
        .build();
    let spell = s.player(P0).hand[0];

    let err = cast_from(&s, P0, spell, vec![], Payment::default()).unwrap_err();

    assert!(matches!(err, InvalidAction::CannotPayCost { .. }), "{err}");
}

fn elfhame(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ELFHAME_SANCTUARY])
        .library(P0, library)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    option(&s, P0, 1)
}

#[test]
fn searching_skips_the_draw_step() {
    let s = elfhame(&[BEAR_CUB, FOREST]);
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);

    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);

    assert_eq!(s.player(P0).hand.len(), 1, "the Forest, and no draw");
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn choosing_to_search_skips_the_draw_even_if_nothing_is_found() {
    // Rule 118.12b: "if you do" checks the choice to search.
    let s = elfhame(&[BEAR_CUB, BEAR_CUB]);
    assert!(s.pending.is_none(), "nothing to find");

    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);

    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
}

fn khalni(elves: usize, forests: usize) -> GameState {
    Scenario::new()
        .battlefield(P0, &vec![LLANOWAR_ELVES; elves])
        .battlefield(P0, &vec![FOREST; forests])
        .hand(P0, &[KHALNI_HYDRA])
        .build()
}

#[test]
fn a_colored_reduction_removes_that_colored_mana() {
    // Khalni Hydra with three green creatures costs {G}{G}{G}{G}{G}.
    let s = khalni(3, 5);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert!(try_cast(&s, P0, &KHALNI_HYDRA, vec![], Payment::tap(&forests[..4])).is_err());

    let s = cast(&s, P0, &KHALNI_HYDRA, vec![], Payment::tap(&forests));

    assert_eq!(s.stack.len(), 1);
}

#[test]
fn a_colored_reduction_beyond_that_color_leaves_nothing_of_it() {
    // Rule 118.7c: nine {G} off eight: the green component is gone and
    // there's no generic component to take the difference.
    let s = khalni(9, 0);

    let s = cast(&s, P0, &KHALNI_HYDRA, vec![], Payment::default());

    assert_eq!(s.stack.len(), 1);
}

#[test]
fn a_colored_reduction_the_cost_has_no_mana_of_reduces_generic() {
    // Rule 118.7b, with an ad-hoc card ({3}{U}, costing {G} less): no real
    // card reduces a cost by a color it lacks without an alternative cost.
    let card = CardDefinition::sorcery(OracleId::new("reduced-by-green"), "Reduced", "{3}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::CostsLessMana {
            mana: ManaCost::parse("{G}").unwrap(),
            times: Amount::Fixed(1),
        });
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .card_in_hand(P0, card)
        .library(P0, &[FOREST])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let spell = s.player(P0).hand[0];

    let s = cast_from(&s, P0, spell, vec![], Payment::tap(&islands)).unwrap();

    assert_eq!(s.stack.len(), 1, "{{2}}{{U}} was enough");
}

fn ghoul_payment(s: &GameState, sacrificed: ObjectId) -> Payment {
    let forest = s.find_all_on_battlefield(P0, &FOREST);
    Payment {
        additional: vec![AdditionalCost::Sacrifice(sacrificed)],
        ..Payment::tap(&forest[..1])
    }
}

#[test]
fn one_sacrifice_pays_only_one_cost() {
    // Rule 118.10: the creature sacrificed for one Hungry Ghoul's ability
    // can't also pay for the other's.
    let s = Scenario::new()
        .battlefield(P0, &[HUNGRY_GHOUL, HUNGRY_GHOUL, BEAR_CUB, FOREST, FOREST])
        .build();
    let ghouls = s.find_all_on_battlefield(P0, &HUNGRY_GHOUL);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = ghoul_payment(&s, bear);
    let s = activate(&s, P0, ghouls[0], 0, vec![], pay.clone()).unwrap();

    let pay = ghoul_payment(&s, bear);
    assert!(activate(&s, P0, ghouls[1], 0, vec![], pay).is_err());
}

/// Rules 118.3 / 701.21a: "sacrifice three creatures" needs three different
/// permanents; naming one creature three times doesn't pay it.
#[test]
fn several_sacrifices_in_one_cost_are_different_permanents() {
    let altar = CardDefinition::artifact(OracleId::new("test-altar"), "Test Altar", "{1}")
        .with_ability(Ability::Activated(ActivatedAbility::new(
            vec![Cost::SacrificeMatching(ObjectFilter::creature()); 3],
            vec![],
            Effect::gain_life(3),
        )));
    let s = Scenario::new()
        .permanent(P0, altar)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let same = Payment {
        additional: vec![AdditionalCost::Sacrifice(bears[0]); 3],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, altar, 0, vec![], same).is_err(),
        "one creature can't be sacrificed three times"
    );
    let three = Payment {
        additional: bears
            .iter()
            .map(|b| AdditionalCost::Sacrifice(*b))
            .collect(),
        ..Payment::from_pool()
    };
    let s = activate(&s, P0, altar, 0, vec![], three).unwrap();
    assert!(s.find_all_on_battlefield(P0, &BEAR_CUB).is_empty());
}

/// Rules 107.3a / 602.2b: "Tap X untapped artifacts you control": exactly
/// X different untapped ones, X announced with the ability.
#[test]
fn tapping_x_untapped_permanents_as_a_cost() {
    let forge = CardDefinition::land(OracleId::new("test-forge"), "Test Forge").with_ability(
        Ability::activated(
            vec![Cost::TapXMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ),
    );
    let s = Scenario::new()
        .permanent(P0, forge)
        .battlefield(P0, &[CHROMATIC_SPHERE, CHROMATIC_SPHERE, CHROMATIC_SPHERE])
        .build();
    let forge = s.find_on_battlefield_named(P0, "Test Forge").unwrap();
    let spheres = s.find_all_on_battlefield(P0, &CHROMATIC_SPHERE);
    let tapping = |ids: &[ObjectId]| Payment {
        additional: vec![AdditionalCost::Tap(ids.to_vec())],
        ..Payment::from_pool()
    };
    let x = |s: &GameState, ids: &[ObjectId], x: u32| {
        activate_x(s, P0, forge, 0, vec![], tapping(ids), x)
    };
    assert!(x(&s, &spheres[..1], 2).is_err(), "X is 2: two of them");
    assert!(
        x(&s, &[spheres[0], spheres[0]], 2).is_err(),
        "two different ones"
    );
    let s = resolve_top(&x(&s, &spheres[..2], 2).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert!(s.object(spheres[1]).unwrap().tapped);
    assert!(!s.object(spheres[2]).unwrap().tapped);
    assert!(
        x(&s, &spheres[1..], 2).is_err(),
        "a tapped one can't be tapped"
    );
}

/// Rules 107.3a / 701.9a: "Discard X cards": exactly X different cards
/// from hand, X announced with the ability; they're discarded as it's
/// activated ("whenever you discard" sees them), and X is `Amount::X`.
#[test]
fn discarding_x_cards_as_a_cost() {
    let altar = CardDefinition::land(OracleId::new("test-discard-altar"), "Test Discard Altar")
        .with_ability(Ability::activated(
            vec![Cost::DiscardX],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ));
    let s = Scenario::new()
        .permanent(P0, altar)
        .hand(P0, &[FOREST, SWAMP, ISLAND])
        .build();
    let altar = s
        .find_on_battlefield_named(P0, "Test Discard Altar")
        .unwrap();
    let hand = s.player(P0).hand.clone();
    let discarding = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
        ..Payment::from_pool()
    };
    let x = |s: &GameState, ids: &[ObjectId], x: u32| {
        activate_x(s, P0, altar, 0, vec![], discarding(ids), x)
    };
    assert!(x(&s, &hand[..1], 2).is_err(), "X is 2: two cards");
    assert!(x(&s, &hand[..3], 2).is_err(), "no more than X");
    assert!(
        x(&s, &[hand[0], hand[0]], 2).is_err(),
        "two different cards"
    );
    let s = x(&s, &hand[..2], 2).unwrap();
    assert_eq!(s.player(P0).hand, vec![hand[2]]);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
    // X = 0 discards nothing.
    let s = resolve_top(&x(&s, &[], 0).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn a_cost_modified_by_a_replacement_is_still_paid() {
    // Rule 118.11: Darksteel Colossus is shuffled into its library instead
    // of going to the graveyard, but it was sacrificed: the ability goes on
    // the stack and resolves.
    let s = Scenario::new()
        .battlefield(P0, &[HUNGRY_GHOUL, DARKSTEEL_COLOSSUS, FOREST])
        .build();
    let ghoul = s.find_on_battlefield(P0, &HUNGRY_GHOUL).unwrap();
    let colossus = s.find_on_battlefield(P0, &DARKSTEEL_COLOSSUS).unwrap();
    let pay = ghoul_payment(&s, colossus);

    let s = activate(&s, P0, ghoul, 0, vec![], pay).unwrap();
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.player(P0).library.len(), 1, "shuffled in instead");
    let s = resolve_top(&s);

    assert_eq!(
        s.object(ghoul)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rule 118.8c: Omen Machine makes a player cast the exiled card "if able";
/// Induce Despair's mandatory "reveal a creature card from your hand" needn't
/// be paid even with a creature card in hand, so they may decline. A spell
/// they can cast (Lightning Bolt) they must.
#[test]
fn cast_if_able_ignores_hidden_zone_additional_costs() {
    let setup = |top: OracleId| {
        Scenario::new()
            .turn(3)
            .step(Step::Upkeep)
            .battlefield(P0, &[OMEN_MACHINE])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[SIEGE_WURM])
            .library(P0, &[top])
            .build()
    };
    let s = advance_until(&setup(INDUCE_DESPAIR), |s| {
        s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let declined = option(&s, P0, 0);
    assert!(declined.pending.is_none());
    // Or cast it, revealing Siege Wurm: -5/-5.
    let despair = s.player(P0).library.first().copied().or_else(|| {
        s.exile
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == "Induce Despair")
    });
    let despair = despair.unwrap();
    let wurm = s.find_in_hand(P0, &SIEGE_WURM).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast = apply(
        &s,
        GameAction::cast(P0, despair)
            .targets(vec![Target::Object(bear)])
            .payment(Payment {
                additional: vec![AdditionalCost::Reveal(wurm)],
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let cast = resolve_top(&cast);
    assert!(cast.find_in_graveyard(P1, &BEAR_CUB).is_some());

    // Lightning Bolt has a legal target: it must be cast.
    let s = advance_until(&setup(LIGHTNING_BOLT), |s| {
        s.turn.step == Step::Draw && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseOption {
                player: P0,
                option: 0
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

fn instant_costing(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new(name), name, cost).spell(vec![], Effect::gain_life(1))
}

/// Rule 118.7a: "instant and sorcery spells you cast with mana value 4 or
/// greater cost {X} less to cast, where X is this creature's power" (The
/// Scarlet Witch): X is the reducing creature's power as the cost is
/// determined, and only matching spells are reduced.
#[test]
fn a_spell_cost_reduction_by_an_amount() {
    let witch = CardDefinition::creature(
        OracleId::new("test-witch"),
        "Test Witch",
        "{2}{R}",
        &[],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell()
            .any_type(&[CardType::Instant, CardType::Sorcery])
            .min_mana_value(4),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
    }));
    let s = Scenario::new()
        .permanent(P0, witch)
        .card_in_hand(P0, instant_costing("big", "{3}{R}"))
        .card_in_hand(P0, instant_costing("small", "{2}{R}"))
        .mana(P0, ManaType::Red, 2)
        .build();
    let big = s.find_in_hand_named(P0, "big").unwrap();
    let small = s.find_in_hand_named(P0, "small").unwrap();
    assert!(
        cast_from(&s, P0, small, vec![], Payment::from_pool()).is_err(),
        "mana value 3: not reduced"
    );
    let s = cast_from(&s, P0, big, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        s.player(P0).mana_pool.total(),
        0,
        "{{3}}{{R}} cost {{1}}{{R}}"
    );
}

/// Rules 118.7b-d: "spells you cast cost {W}{U}{B}{R}{G} less to cast":
/// each colored symbol reduces that mana, or generic mana when the cost has
/// none of it left.
#[test]
fn a_spell_cost_reduction_by_mana_symbols() {
    let aang = CardDefinition::creature(OracleId::new("test-aang"), "Test Aang", "{3}", &[], 1, 1)
        .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
            ObjectFilter::spell(),
            "{W}{U}{B}{R}{G}",
        )));
    let s = Scenario::new()
        .permanent(P0, aang)
        .card_in_hand(P0, instant_costing("pricey", "{5}{R}{R}"))
        .card_in_hand(P0, instant_costing("cheap", "{2}{G}"))
        .mana(P0, ManaType::Red, 2)
        .build();
    // {5}{R}{R}: {R} removes one {R}; {W}{U}{B}{G} remove four generic.
    let pricey = s.find_in_hand_named(P0, "pricey").unwrap();
    let after = cast_from(&s, P0, pricey, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0, "it cost {{1}}{{R}}");
    // {2}{G} is reduced to nothing.
    let cheap = s.find_in_hand_named(P0, "cheap").unwrap();
    let after = cast_from(&s, P0, cheap, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 2);
}

/// Rules 118.7b-c: "costs {U} (or {1}) less to cast for each [object]":
/// the symbol reduction once per matching object, each {U} reducing {U}
/// while the cost has one and generic mana after that; with no matching
/// object, no reduction.
#[test]
fn a_mana_symbol_cost_reduction_for_each_matching_object() {
    let reducer = CardDefinition::creature(
        OracleId::new("test-flood-reducer"),
        "Test Flood Reducer",
        "{3}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::cost_reduction_mana_per(
        ObjectFilter::spell(),
        "{U}",
        ObjectFilter::permanent()
            .with(Predicate::Type(vec![CardType::Land]))
            .you_control()
            .with_counter(flood()),
    )));
    let position = |flooded: &[OracleId]| {
        let mut b = Scenario::new()
            .permanent(P0, reducer.clone())
            .battlefield(P0, &[ISLAND, FOREST, MOUNTAIN])
            .card_in_hand(P0, instant_costing("blue", "{2}{U}"))
            .mana(P0, ManaType::Red, 3);
        for land in flooded {
            b = b.counters(P0, land, flood(), 1);
        }
        b.build()
    };
    // No flooded land: {2}{U} can't be paid with red mana.
    let s = position(&[]);
    let blue = s.find_in_hand_named(P0, "blue").unwrap();
    assert!(cast_from(&s, P0, blue, vec![], Payment::from_pool()).is_err());
    // One: {1}{U}{U}... {U} removes the {U}: {2} left.
    let s = position(&[ISLAND]);
    let blue = s.find_in_hand_named(P0, "blue").unwrap();
    let after = cast_from(&s, P0, blue, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 1, "it cost {{2}}");
    // Three: the {U}, then two generic: it costs {0}.
    let s = position(&[ISLAND, FOREST, MOUNTAIN]);
    let blue = s.find_in_hand_named(P0, "blue").unwrap();
    let after = cast_from(&s, P0, blue, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 3, "it cost {{0}}");
}

fn flood() -> CounterKind {
    CounterKind::Named("flood".into())
}

/// Rules 601.2i / 601.2f: "the first instant or sorcery spell you cast
/// each turn costs {1} less": the spell being cast counts itself among the
/// matching spells; spells of other kinds cast before it don't count.
#[test]
fn a_cost_reduction_for_the_first_spell_of_a_kind_each_turn() {
    let reducer = CardDefinition::creature(
        OracleId::new("test-first-reducer"),
        "Test First Reducer",
        "{3}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_among_spells_this_turn(
            1,
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
        ),
        amount: 1,
        per: None,
    }));
    let s = Scenario::new()
        .permanent(P0, reducer)
        .card_in_hand(P0, test_artifact("trinket", "{1}"))
        .card_in_hand(P0, instant_costing("first", "{1}"))
        .card_in_hand(P0, instant_costing("second", "{1}"))
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let trinket = s.find_in_hand_named(P0, "trinket").unwrap();
    let s = resolve_top(&cast_from(&s, P0, trinket, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.player(P0).mana_pool.total(),
        1,
        "an artifact isn't reduced"
    );
    let first = s.find_in_hand_named(P0, "first").unwrap();
    let s = resolve_top(&cast_from(&s, P0, first, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.player(P0).mana_pool.total(),
        1,
        "the first instant, after an artifact: free"
    );
    let second = s.find_in_hand_named(P0, "second").unwrap();
    let s = cast_from(&s, P0, second, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0, "the second pays {{1}}");
}

fn test_artifact(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(name), name, cost)
}

/// Rules 118.7a / 601.2i: "the second spell you cast each turn costs {2}
/// less to cast" (Uthros Psionicist): the spell being cast counts itself.
#[test]
fn a_cost_reduction_for_the_second_spell_each_turn() {
    let psionicist = CardDefinition::creature(
        OracleId::new("test-psionicist"),
        "Test Psionicist",
        "{2}{U}",
        &[],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_spell_this_turn(2),
        amount: 2,
        per: None,
    }));
    let s = Scenario::new()
        .permanent(P0, psionicist)
        .card_in_hand(P0, instant_costing("first", "{2}{R}"))
        .card_in_hand(P0, instant_costing("second", "{2}{R}"))
        .mana(P0, ManaType::Red, 4)
        .build();
    let first = s.find_in_hand_named(P0, "first").unwrap();
    let second = s.find_in_hand_named(P0, "second").unwrap();
    let s = cast_from(&s, P0, first, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1, "the first isn't reduced");
    let s = cast_from(&s, P0, second, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0, "the second costs {{R}}");
}

/// Rules 118.7 / 607.2d: "spells of the chosen type you cast cost {1}
/// less": the filter is judged relative to the permanent that chose.
#[test]
fn a_cost_reduction_for_the_chosen_type() {
    let herald = CardDefinition::artifact(OracleId::new("test-herald"), "Herald", "{0}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().chosen_type(),
            amount: 1,
            per: None,
        }));
    let s = Scenario::new()
        .card_in_hand(P0, herald)
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let herald = s.find_in_hand_named(P0, "Herald").unwrap();
    let s = resolve_top(&cast_from(&s, P0, herald, vec![], Payment::from_pool()).unwrap());
    let s = name(&s, P0, "Bear");
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rules 118.7a / 601.2f: "[spells] you cast cost {1} less for each other
/// creature you control": the objects counted are judged relative to the
/// permanent with the reduction ("other" than it), not to the spell.
#[test]
fn a_cost_reduction_per_object_counts_relative_to_the_reducing_permanent() {
    let reducer = CardDefinition::creature(
        OracleId::new("test-per-reducer"),
        "Test Per Reducer",
        "{3}",
        &[],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell(),
        amount: 1,
        per: Some(ObjectFilter::creature().you_control().other()),
    }));
    let s = Scenario::new()
        .permanent(P0, reducer)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, instant_costing("spell", "{3}"))
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let spell = s.find_in_hand_named(P0, "spell").unwrap();
    let after = cast_from(&s, P0, spell, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        after.player(P0).mana_pool.total(),
        1,
        "one other creature: {{1}} less, so it cost {{2}}"
    );
}

fn tapper(costs_less: Amount, target: TargetSpec) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-tapper"),
        "Test Tapper",
        "{1}{W}",
        &[],
        1,
        3,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        costs_less: Some(costs_less),
        ..ActivatedAbility::new(
            vec![Cost::Mana(ManaCost::parse("{2}").unwrap()), Cost::Tap],
            vec![target],
            Effect::Tap(Objects::Target(0)),
        )
    }))
}

/// Rules 602.2b / 601.2f: "this ability costs {1} less to activate if it
/// targets a creature with power 3 or less" (Raft Security Officer): the
/// reduction is determined with the chosen target.
#[test]
fn an_activation_cost_reduction_depending_on_the_target() {
    let less = Amount::IfElse {
        condition: Box::new(Condition::Matches {
            what: Objects::Target(0),
            filter: ObjectFilter::creature().max_power(3),
        }),
        then: Box::new(Amount::Fixed(1)),
        otherwise: Box::new(Amount::Fixed(0)),
    };
    let s = Scenario::new()
        .permanent(P0, tapper(less, TargetSpec::creature()))
        .battlefield(P1, &[BEAR_CUB, SIEGE_WURM])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Tapper").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    assert!(
        activate(
            &s,
            P0,
            me,
            0,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err(),
        "power 5: {{2}}"
    );
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rules 602.2b / 118.7a: "this ability costs {2} less to activate if you
/// control a creature with a +1/+1 counter on it" (Starport Security).
#[test]
fn a_conditional_activation_cost_reduction() {
    let less = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                what: Aggregate::Count,
            },
            n: 1,
        }),
        then: Box::new(Amount::Fixed(2)),
        otherwise: Box::new(Amount::Fixed(0)),
    };
    let base = || {
        Scenario::new()
            .permanent(P0, tapper(less.clone(), TargetSpec::creature()))
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[SIEGE_WURM])
    };
    let s = base().build();
    let me = s.find_on_battlefield_named(P0, "Test Tapper").unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    assert!(
        activate(
            &s,
            P0,
            me,
            0,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = base()
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Tapper").unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let s = activate(
        &s,
        P0,
        me,
        0,
        vec![Target::Object(wurm)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.object(me).unwrap().tapped);
}

/// Rules 602.2b / 601.2f: increases are added to an activation cost before
/// any reduction applies: one of equip abilities ("equip abilities you
/// activate cost {3} less"), an equip ability's own, and a power-up ability's
/// by its permanent's mana cost (702.193a) too.
#[test]
fn a_keyword_abilitys_reduction_comes_after_increases() {
    let named = |id: &str, name| CardDefinition::enchantment(OracleId::new(id), name, "{0}");
    let dearer = named("test-dearer", "Dearer").with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(ObjectFilter::in_zone(FilterZone::Any), "{2}"),
    ));
    let cheaper = named("test-cheaper", "Cheaper").with_ability(Ability::Static(
        StaticAbility::EquipCostReduction {
            targeting: None,
            equipment: None,
            amount: 2,
        },
    ));
    let gear = |equip| {
        CardDefinition::artifact(OracleId::new("test-gear"), "Gear", "{0}")
            .with_subtypes(&["Equipment"])
            .with_ability(equip)
    };
    let brute = CardDefinition::creature(
        OracleId::new("test-brute"),
        "Brute",
        "{R}{R}",
        &["Ogre"],
        2,
        2,
    )
    .with_ability(Ability::power_up(
        vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
        vec![],
        Effect::plus_one_counters_on_self(1),
    ));
    // The least of three mana that pays for the first ability of `name`.
    let costs = |s: Scenario, name: &str, targets: &dyn Fn(&GameState) -> Vec<Target>| {
        let s = s
            .permanent(P0, dearer.clone())
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let source = s.find_on_battlefield_named(P0, name).unwrap();
        let after = activate(&s, P0, source, 0, targets(&s), Payment::from_pool()).unwrap();
        3 - after.player(P0).mana_pool.total()
    };
    let bear = |s: &GameState| {
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        vec![Target::Object(bear)]
    };
    let equipping = |gear| {
        Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .permanent(P0, gear)
    };
    let one = gear(Ability::equip("{1}"));
    assert_eq!(costs(equipping(one.clone()), "Gear", &bear), 3);
    let s = equipping(one).permanent(P0, cheaper);
    assert_eq!(costs(s, "Gear", &bear), 1, "{{1}}{{2}} less {{2}}");
    let own = gear(Ability::EquipCostsLess {
        cost: ManaCost::parse("{1}").unwrap(),
        less: Amount::Fixed(2),
    });
    assert_eq!(costs(equipping(own), "Gear", &bear), 1);
    // Entering this turn, it reduces the cost by {R}{R}.
    let s = Scenario::new()
        .permanent(P0, dearer.clone())
        .card_in_hand(P0, brute)
        .mana(P0, ManaType::Red, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Brute").unwrap();
    let two = Payment {
        pool: Some(vec![0, 1]),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], two).unwrap());
    let brute = s.find_on_battlefield_named(P0, "Brute").unwrap();
    let after = activate(&s, P0, brute, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(
        after.player(P0).mana_pool.total(),
        2,
        "{{1}}{{2}} less {{2}}"
    );
}

/// Rules 602.2b / 118.7a: "activated abilities of artifact tokens you
/// control cost {1} less to activate" (Mutagen Man): only those sources,
/// and not an opponent's.
#[test]
fn a_static_activation_cost_reduction() {
    let man =
        CardDefinition::creature(OracleId::new("test-ooze"), "Test Ooze", "{G}{G}", &[], 2, 3)
            .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(true)
                    .you_control(),
                Amount::Fixed(1),
            )));
    let gadget = |name: &str| {
        let mut t = CardDefinition::artifact_token(name, &[]);
        t.abilities.push(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
        t
    };
    let board = |active| {
        Scenario::new()
            .active_player(active)
            .permanent(P0, man.clone())
            .permanent(P0, gadget("Mine"))
            .permanent(P1, gadget("Theirs"))
            .build()
    };
    let s = board(P0);
    let mine = s.find_on_battlefield_named(P0, "Mine").unwrap();
    let s = activate(&s, P0, mine, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(resolve_top(&s).player(P0).life, 21, "{{1}} less: free");
    let s = board(P1);
    let theirs = s.find_on_battlefield_named(P1, "Theirs").unwrap();
    assert!(activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).is_err());
}

/// Rules 602.2b / 601.2f / 118.7a: "activated abilities of Equipment you
/// control that target this creature cost {1} less to activate" (Bladegraft
/// Aspirant): judged with the chosen targets, for any activated ability of
/// such an Equipment (equip included), and only when it targets this
/// creature.
#[test]
fn an_activation_cost_reduction_for_abilities_that_target_this_creature() {
    let aspirant = CardDefinition::creature(
        OracleId::new("test-aspirant"),
        "Test Aspirant",
        "{R}",
        &[],
        2,
        3,
    )
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction_targeting(
            ObjectFilter::permanent().subtype("Equipment").you_control(),
            ObjectFilter::attached_self(),
            Amount::Fixed(1),
        ),
    ));
    let other =
        CardDefinition::creature(OracleId::new("test-other"), "Test Other", "{R}", &[], 1, 1);
    let rod = CardDefinition::equipment(OracleId::new("test-rod"), "Test Rod", "{1}", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 0),
            )
            .with_text("{2}: Target creature gets +1/+0 until end of turn."),
        );
    let s = Scenario::new()
        .permanent(P0, aspirant)
        .permanent(P0, other)
        .permanent(P0, rod)
        .mana(P0, ManaType::Red, 1)
        .build();
    let aspirant = s.find_on_battlefield_named(P0, "Test Aspirant").unwrap();
    let other = s.find_on_battlefield_named(P0, "Test Other").unwrap();
    let rod = s.find_on_battlefield_named(P0, "Test Rod").unwrap();
    let pump = ability_index(&s, rod, "Target creature gets");
    let pumped = activate(
        &s,
        P0,
        rod,
        pump,
        vec![Target::Object(aspirant)],
        Payment::from_pool(),
    )
    .expect("{1} less: one mana");
    assert_eq!(resolve_top(&pumped).power(aspirant), Some(3));
    assert!(
        activate(
            &s,
            P0,
            rod,
            pump,
            vec![Target::Object(other)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature: the full {{2}}"
    );
    // Equip is an activated ability of the Equipment too.
    let equip = s
        .object(rod)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap();
    let equipped = activate(
        &s,
        P0,
        rod,
        equip,
        vec![Target::Object(aspirant)],
        Payment::from_pool(),
    )
    .expect("equip for {1}");
    assert_eq!(
        resolve_top(&equipped).object(rod).unwrap().attached_to,
        Some(aspirant)
    );
}

/// Rules 118.12 / 119.4: "you may pay life equal to [amount]. If you do,
/// ...": the amount is computed as the cost is asked for, and more life
/// than the player has can't be paid.
#[test]
fn a_resolution_cost_of_life_equal_to_an_amount() {
    let sorcery = |amount: Amount| {
        CardDefinition::sorcery(OracleId::new("test-price"), "Test Price", "{0}").spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life { amount },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
    };
    let run = |amount: Amount| {
        let s = Scenario::new()
            .card_in_hand(P0, sorcery(amount))
            .library(P0, &[FOREST])
            .life(P0, 7)
            .build();
        let card = s.find_in_hand_named(P0, "Test Price").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let half = Amount::Half {
        of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
        round_up: true,
    };
    let s = run(half);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { life: 4, .. },
            ..
        })
    ));
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).life, 3);
    assert_eq!(paid.player(P0).hand.len(), 1, "drew");
    // Rule 119.4: 8 life can't be paid from 7.
    let s = run(Amount::Fixed(8));
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// Rule 118.8: additional costs with a choice: "discard a card or pay
/// {2}", "pay 3 life or pay {2}" (119.4: life only if you have it), and
/// "sacrifice an artifact or discard a nonland card" (one or the other).
#[test]
fn or_costs_discard_life_sacrifice() {
    let discard_or_pay = CardDefinition::instant(
        OracleId::new("test-discard-or-pay"),
        "Test Discard Or Pay",
        "{0}",
    )
    .with_ability(Ability::AdditionalCost(Cost::DiscardOrPay {
        filter: ObjectFilter::card_in_hand(),
        mana: ManaCost::parse("{2}").unwrap(),
    }))
    .spell(vec![], Effect::gain_life(1));
    let life_or_pay =
        CardDefinition::instant(OracleId::new("test-life-or-pay"), "Test Life Or Pay", "{0}")
            .with_ability(Ability::AdditionalCost(Cost::LifeOrPay {
                life: 3,
                mana: ManaCost::parse("{2}").unwrap(),
            }))
            .spell(vec![], Effect::draw(1));
    let sac_or_discard = CardDefinition::instant(
        OracleId::new("test-sac-or-discard"),
        "Test Sac Or Discard",
        "{0}",
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeOrDiscard {
        sacrifice: ObjectFilter::permanent().with_type(CardType::Artifact),
        discard: ObjectFilter::card_in_hand().not_type(CardType::Land),
    }))
    .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, CHROMATIC_SPHERE])
        .hand(P0, &[BEAR_CUB, FOREST])
        .card_in_hand(P0, discard_or_pay)
        .card_in_hand(P0, life_or_pay)
        .card_in_hand(P0, sac_or_discard)
        .library(P0, &[FOREST; 2])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let thopter = s.find_on_battlefield(P0, &CHROMATIC_SPHERE).unwrap();
    let with = |extra: Vec<AdditionalCost>, lands: &[ObjectId]| Payment {
        additional: extra,
        ..Payment::tap(lands)
    };

    let card = s.find_in_hand_named(P0, "Test Discard Or Pay").unwrap();
    let d = cast_from(
        &s,
        P0,
        card,
        vec![],
        with(vec![AdditionalCost::Discard(cub)], &[]),
    )
    .unwrap();
    assert!(d.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        cast_from(&s, P0, card, vec![], with(vec![], &[])).is_err(),
        "{{2}} unpaid"
    );
    let m = cast_from(&s, P0, card, vec![], with(vec![], &forests)).unwrap();
    assert!(m.find_in_hand(P0, &BEAR_CUB).is_some());

    let card = s.find_in_hand_named(P0, "Test Life Or Pay").unwrap();
    let life = s.player(P0).life;
    let l = cast_from(
        &s,
        P0,
        card,
        vec![],
        with(vec![AdditionalCost::PayLife], &[]),
    )
    .unwrap();
    assert_eq!(l.player(P0).life, life - 3);
    let m = cast_from(&s, P0, card, vec![], with(vec![], &forests)).unwrap();
    assert_eq!(m.player(P0).life, life);

    let card = s.find_in_hand_named(P0, "Test Sac Or Discard").unwrap();
    let sac = cast_from(
        &s,
        P0,
        card,
        vec![],
        with(vec![AdditionalCost::Sacrifice(thopter)], &[]),
    )
    .unwrap();
    assert!(sac.find_in_graveyard(P0, &CHROMATIC_SPHERE).is_some());
    let dis = cast_from(
        &s,
        P0,
        card,
        vec![],
        with(vec![AdditionalCost::Discard(cub)], &[]),
    )
    .unwrap();
    assert!(dis.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            with(vec![AdditionalCost::Discard(land)], &[])
        )
        .is_err(),
        "a land isn't a nonland card"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            with(
                vec![
                    AdditionalCost::Sacrifice(thopter),
                    AdditionalCost::Discard(cub)
                ],
                &[]
            )
        )
        .is_err(),
        "only one"
    );
    assert!(cast_from(&s, P0, card, vec![], with(vec![], &[])).is_err());
}

/// Rules 118.8 / 601.2b: an additional cost with several options
/// ("sacrifice a creature, discard a card, or pay 4 life", `Cost::OneOf`):
/// the payment names the option (`AdditionalCost::OneOf`) and pays it like
/// that cost alone; exactly one option is paid.
#[test]
fn one_of_several_costs_is_paid_as_the_option_named() {
    let three_way = CardDefinition::instant(
        OracleId::new("test-three-way-cost"),
        "Test Three Way Cost",
        "{0}",
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::SacrificeMatching(ObjectFilter::creature()),
        Cost::DiscardCard,
        Cost::PayLife(4),
    ])))
    .spell(vec![], Effect::draw(1));
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .card_in_hand(P0, three_way)
        .library(P0, &[FOREST; 2])
        .build();
    let card = s.find_in_hand_named(P0, "Test Three Way Cost").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let life = s.player(P0).life;
    let cast_with =
        |extra: Vec<AdditionalCost>| cast_from(&s, P0, card, vec![], with_additional(extra));

    let sac = cast_with(vec![
        AdditionalCost::OneOf(0),
        AdditionalCost::Sacrifice(cub),
    ])
    .unwrap();
    assert!(sac.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(sac.player(P0).life, life);
    let dis = cast_with(vec![
        AdditionalCost::OneOf(1),
        AdditionalCost::Discard(land),
    ])
    .unwrap();
    assert!(dis.find_in_graveyard(P0, &FOREST).is_some());
    assert!(dis.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let paid = cast_with(vec![AdditionalCost::OneOf(2)]).unwrap();
    assert_eq!(paid.player(P0).life, life - 4);
    assert!(paid.find_on_battlefield(P0, &BEAR_CUB).is_some());

    assert!(cast_with(vec![]).is_err(), "an option must be named");
    assert!(
        cast_with(vec![AdditionalCost::OneOf(3)]).is_err(),
        "no fourth option"
    );
    assert!(
        cast_with(vec![AdditionalCost::OneOf(0)]).is_err(),
        "the sacrifice option needs a creature named"
    );
    assert!(
        cast_with(vec![AdditionalCost::OneOf(2), AdditionalCost::OneOf(1)]).is_err(),
        "only one option"
    );
    // Rule 119.4: 4 life can't be paid from 3.
    let mut low = s.clone();
    low.player_mut(P0).life = 3;
    assert!(
        cast_from(
            &low,
            P0,
            card,
            vec![],
            with_additional(vec![AdditionalCost::OneOf(2)])
        )
        .is_err()
    );

    // The client is offered the three options, each with its own choices.
    let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
    let choice = info
        .costs
        .iter()
        .find(|c| c.kind == mtg_engine::queries::CostChoiceKind::OneOf)
        .expect("a OneOf choice");
    assert_eq!(choice.options.len(), 3);
    assert_eq!(choice.options[0].choices[0].candidates, vec![cub]);
    assert_eq!(choice.options[1].choices[0].candidates, vec![land]);
    assert!(choice.options[2].choices.is_empty());
    assert_eq!(choice.options[2].label, "Pay 4 life");
    assert!(choice.options[0].choices[0].prompt.starts_with("Sacrifice"));
}

/// Rules 118.8 / 602.2b: an activation cost with a choice that includes
/// mana ("pay {2} or sacrifice a creature"): the mana option adds to the
/// ability's mana cost.
#[test]
fn one_of_with_a_mana_option_in_an_activation_cost() {
    let altar = CardDefinition::artifact(
        OracleId::new("test-one-of-altar"),
        "Test One Of Altar",
        "{0}",
    )
    .with_ability(
        Ability::activated(
            vec![Cost::OneOf(vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ])],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Pay {2} or sacrifice a creature: You gain 3 life."),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST])
        .permanent(P0, altar)
        .build();
    let altar = s
        .find_on_battlefield_named(P0, "Test One Of Altar")
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let paid = activate(
        &s,
        P0,
        altar,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::OneOf(0)],
            ..Payment::tap(&forests)
        },
    )
    .unwrap();
    assert!(paid.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(
        activate(
            &s,
            P0,
            altar,
            0,
            vec![],
            with_additional(vec![AdditionalCost::OneOf(0)])
        )
        .is_err(),
        "{{2}} unpaid"
    );
    let sac = activate(
        &s,
        P0,
        altar,
        0,
        vec![],
        with_additional(vec![
            AdditionalCost::OneOf(1),
            AdditionalCost::Sacrifice(cub),
        ]),
    )
    .unwrap();
    assert!(sac.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(resolve_top(&sac).player(P0).life, s.player(P0).life + 3);
}

/// Rules 602.2b / 701.26b / 118.3: "Untap N tapped [filter] you control"
/// (`Cost::UntapMatching`): exactly N different tapped permanents you
/// control matching the filter, named in the payment
/// (`AdditionalCost::Untap`), become untapped; summoning sickness doesn't
/// matter (only {Q} is a creature's own untap symbol).
#[test]
fn untap_matching_untaps_the_named_tapped_permanents() {
    let fountain = CardDefinition::artifact(
        OracleId::new("test-untap-fountain"),
        "Test Untap Fountain",
        "{0}",
    )
    .with_ability(
        Ability::activated(
            vec![Cost::UntapMatching {
                filter: ObjectFilter::creature().you_control(),
                count: 2,
            }],
            vec![],
            Effect::draw(1),
        )
        .with_text("Untap two tapped creatures you control: Draw a card."),
    );
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .battlefield(P0, &[RUNECLAW_BEAR])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .permanent(P0, fountain)
        .library(P0, &[FOREST; 2])
        .build();
    let fountain = s
        .find_on_battlefield_named(P0, "Test Untap Fountain")
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let runeclaw = s.find_on_battlefield(P0, &RUNECLAW_BEAR).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let go = |ids: Vec<ObjectId>| {
        activate(
            &s,
            P0,
            fountain,
            0,
            vec![],
            with_additional(vec![AdditionalCost::Untap(ids)]),
        )
    };
    let done = go(vec![cub, bears]).unwrap();
    assert!(!done.object(cub).unwrap().tapped);
    assert!(!done.object(bears).unwrap().tapped);
    assert_eq!(resolve_top(&done).player(P0).hand.len(), 1);
    assert!(go(vec![cub]).is_err(), "two needed");
    assert!(go(vec![cub, cub]).is_err(), "two different");
    assert!(
        go(vec![cub, runeclaw]).is_err(),
        "an untapped one can't be untapped"
    );
    assert!(go(vec![cub, theirs]).is_err(), "only creatures you control");
    // The client is offered the tapped creatures it controls.
    let choices = mtg_engine::queries::cost_choices(
        &s,
        P0,
        fountain,
        &[Cost::UntapMatching {
            filter: ObjectFilter::creature().you_control(),
            count: 2,
        }],
    );
    assert_eq!(choices[0].kind, mtg_engine::queries::CostChoiceKind::Untap);
    assert_eq!(choices[0].count, 2);
    let mut candidates = choices[0].candidates.clone();
    candidates.sort();
    let mut mine = vec![cub, bears];
    mine.sort();
    assert_eq!(candidates, mine);
}

fn with_additional(extra: Vec<AdditionalCost>) -> Payment {
    Payment {
        additional: extra,
        ..Payment::default()
    }
}

/// Rules 601.2b / 118.8: "as an additional cost to cast this spell, choose
/// a creature you control": exactly one matching object, which the spell
/// then refers to (its power as it last existed, 608.2h).
#[test]
fn choosing_an_object_as_an_additional_cost() {
    let chooser = CardDefinition::instant(OracleId::new("test-chooser"), "Test Chooser", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseObject(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::ChosenForCost,
                    what: Quantity::Power,
                },
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, chooser)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SERRA_ANGEL, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Chooser").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let at = vec![Target::Player(P1)];
    assert!(
        cast_from(&s, P0, card, at.clone(), Payment::default()).is_err(),
        "one must be chosen"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            at.clone(),
            with_additional(vec![AdditionalCost::Choose(theirs)])
        )
        .is_err(),
        "not a creature you control"
    );
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            at.clone(),
            Payment {
                additional: vec![AdditionalCost::Choose(angel)],
                ..Payment::tap(&[mountain])
            }
        )
        .is_err(),
        "a spell without the cost chooses nothing"
    );

    let s = cast_from(
        &s,
        P0,
        card,
        at,
        with_additional(vec![AdditionalCost::Choose(angel)]),
    )
    .unwrap();

    assert!(
        s.find_on_battlefield(P0, &SERRA_ANGEL).is_some(),
        "nothing happens to it"
    );
    assert_eq!(resolve_top(&s).player(P1).life, 16);
}

/// Rule 601.2b: "you may choose a creature type and behold two creatures of
/// that type": the type is named in the payment and is the spell's chosen
/// type for the rest of the cost and as it resolves.
#[test]
fn choosing_a_creature_type_as_part_of_a_cost() {
    let spell = CardDefinition::sorcery(OracleId::new("test-reunion"), "Test Reunion", "{0}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::ChooseCreatureType))
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .chosen_type(),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![],
            Effect::when(
                Condition::All(vec![
                    Condition::AdditionalCostPaid,
                    // "A creature you control of the chosen type".
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::creature().you_control().chosen_type(),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                ]),
                Effect::gain_life(5),
            ),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Reunion").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let paying = |extra: Vec<AdditionalCost>| {
        let mut all = vec![AdditionalCost::OptionalCost];
        all.extend(extra);
        with_additional(all)
    };
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            paying(vec![AdditionalCost::Behold(angel)])
        )
        .is_err(),
        "a creature type must be chosen"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            paying(vec![
                AdditionalCost::CreatureType("Bear".into()),
                AdditionalCost::Behold(angel)
            ])
        )
        .is_err(),
        "Serra Angel isn't a Bear"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            paying(vec![
                AdditionalCost::CreatureType("Forest".into()),
                AdditionalCost::Behold(angel)
            ])
        )
        .is_err(),
        "not a creature type"
    );
    assert!(
        cast_from(
            &s,
            P0,
            card,
            vec![],
            with_additional(vec![AdditionalCost::CreatureType("Angel".into())])
        )
        .is_err(),
        "the optional cost isn't paid"
    );

    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        paying(vec![
            AdditionalCost::CreatureType("angel".into()),
            AdditionalCost::Behold(angel),
        ]),
    )
    .unwrap();

    let spell = spell_at(&s, 0);
    assert_eq!(
        s.object(spell).unwrap().chosen_creature_type.as_deref(),
        Some("Angel")
    );
    assert_eq!(resolve_top(&s).player(P0).life, 25);
}

/// Rules 118.3 / 602.2b / 107.4: "exile any number of black cards from
/// your graveyard with three or more black mana symbols among their mana
/// costs": different matching cards meeting the requirement together; the
/// effect sees "those exiled cards".
#[test]
fn exiling_any_number_of_cards_with_mana_symbols_as_a_cost() {
    let exiler = CardDefinition::artifact(OracleId::new("test-exiler"), "Test Exiler", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .color(Color::Black),
                    together: vec![Together::ManaSymbolsAtLeast {
                        color: Color::Black,
                        n: 3,
                    }],
                }],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::ExiledForCost,
                        what: Aggregate::Count,
                    },
                },
            )
            .with_text("Exile any number of black cards: You gain 1 life for each."),
        );
    let s = Scenario::new()
        .permanent(P0, exiler)
        .graveyard(
            P0,
            &[RONIN_SHADOW_STALKER, GWENOM_REMORSELESS, LIGHTNING_BOLT],
        )
        .build();
    let exiler = s.find_on_battlefield_named(P0, "Test Exiler").unwrap();
    let ronin = s.find_in_graveyard(P0, &RONIN_SHADOW_STALKER).unwrap();
    let gwenom = s.find_in_graveyard(P0, &GWENOM_REMORSELESS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let exiling = |ids: &[ObjectId]| {
        with_additional(ids.iter().map(|id| AdditionalCost::Exile(*id)).collect())
    };
    let try_with = |ids: &[ObjectId]| activate(&s, P0, exiler, 0, vec![], exiling(ids));
    assert!(try_with(&[gwenom]).is_err(), "two black symbols");
    assert!(try_with(&[gwenom, bolt]).is_err(), "not a black card");
    assert!(try_with(&[gwenom, gwenom]).is_err(), "different cards");

    let s = resolve_top(&try_with(&[gwenom, ronin]).unwrap());

    assert!(s.player(P0).graveyard.len() == 1, "both exiled");
    assert_eq!(s.exile.len(), 2);
    assert_eq!(s.player(P0).life, 22, "two cards exiled for the cost");
}

fn with_costs(name: &str, costs: Vec<Cost>, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, "{0}")
        .with_ability(Ability::activated(costs, vec![], effect))
}

/// Rules 118.3 / 602.2b: "exile two cards from your graveyard" is two
/// costs, each paid with a different card.
#[test]
fn exiling_several_cards_needs_different_cards() {
    let one = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own());
    let s = Scenario::new()
        .permanent(
            P0,
            with_costs("Urn", vec![one(), one()], Effect::gain_life(1)),
        )
        .graveyard(P0, &[FOREST, BEAR_CUB])
        .build();
    let urn = s.find_on_battlefield_named(P0, "Urn").unwrap();
    let cards = s.player(P0).graveyard.clone();
    let exile = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    assert!(activate(&s, P0, urn, 0, vec![], exile(&cards[..1])).is_err());
    assert!(activate(&s, P0, urn, 0, vec![], exile(&[cards[0], cards[0]])).is_err());
    let s = activate(&s, P0, urn, 0, vec![], exile(&cards)).unwrap();
    assert!(s.player(P0).graveyard.is_empty());
    assert_eq!(s.exile.len(), 2);
}

/// Rules 118.3 / 602.2b (Thelon of Havenwood: "Exile a Fungus card from a
/// graveyard"): a cost exiling a card from a graveyard takes it from any
/// graveyard its filter allows, an opponent's too; "from your graveyard"
/// (the filter's owner) still allows only the payer's. Queries offer the
/// same cards.
#[test]
fn rule_118_3_exiling_a_card_from_any_graveyard_as_a_cost() {
    let any = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().with_type(CardType::Land));
    let yours = || {
        Cost::ExileMatching(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Land)
                .you_own(),
        )
    };
    let s = Scenario::new()
        .permanent(P0, with_costs("Urn", vec![any()], Effect::gain_life(1)))
        .permanent(P0, with_costs("Jar", vec![yours()], Effect::gain_life(1)))
        .graveyard(P1, &[FOREST])
        .build();
    let urn = s.find_on_battlefield_named(P0, "Urn").unwrap();
    let jar = s.find_on_battlefield_named(P0, "Jar").unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let exile = Payment {
        additional: vec![AdditionalCost::Exile(forest)],
        ..Payment::default()
    };
    // Queries: the opponent's card is offered for "a graveyard" only.
    assert!(queries::can_activate(&s, P0, urn, 0));
    assert!(!queries::can_activate(&s, P0, jar, 0));
    let choices = queries::cost_choices(&s, P0, urn, &[any()]);
    assert_eq!(choices[0].candidates, vec![forest]);
    let choices = queries::cost_choices(&s, P0, jar, &[yours()]);
    assert!(choices[0].candidates.is_empty());
    assert!(activate(&s, P0, jar, 0, vec![], exile.clone()).is_err());
    let s = activate(&s, P0, urn, 0, vec![], exile).unwrap();
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.exile.len(), 1);
}

/// Rules 119.4 / 107.1a: "pay half your life, rounded up".
#[test]
fn paying_life_equal_to_an_amount() {
    let half = Cost::PayLifeAmount(Amount::Half {
        of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
        round_up: true,
    });
    let s = Scenario::new()
        .permanent(P0, with_costs("Pact", vec![half], Effect::draw(1)))
        .library(P0, &[FOREST])
        .life(P0, 7)
        .build();
    let pact = s.find_on_battlefield_named(P0, "Pact").unwrap();
    let s = activate(&s, P0, pact, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).life, 3, "4 of 7 paid");
}

/// Rules 701.9b / 118.3: "discard a card at random" needs a card in hand;
/// nobody chooses which.
#[test]
fn discarding_a_card_at_random_as_a_cost() {
    let helm = || with_costs("Helm", vec![Cost::DiscardAtRandom], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, helm())
        .hand(P0, &[FOREST, BEAR_CUB])
        .build();
    let id = s.find_on_battlefield_named(P0, "Helm").unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let s = Scenario::new().permanent(P0, helm()).build();
    let id = s.find_on_battlefield_named(P0, "Helm").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 701.9a: "discard your hand" discards every card in it, and can be
/// paid with no cards in hand.
#[test]
fn discarding_your_hand_as_a_cost() {
    let slate = || with_costs("Slate", vec![Cost::DiscardHand], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, slate())
        .hand(P0, &[FOREST, BEAR_CUB])
        .build();
    let id = s.find_on_battlefield_named(P0, "Slate").unwrap();
    let s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    let s = Scenario::new().permanent(P0, slate()).build();
    let id = s.find_on_battlefield_named(P0, "Slate").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_ok());
}

/// Rules 121.1 / 701.9a: "discard the last card you drew this turn": only
/// that card, still in hand, can pay it.
#[test]
fn discarding_the_last_card_drawn_this_turn() {
    let ring = with_costs(
        "Ring",
        vec![Cost::DiscardMatching(
            ObjectFilter::card_in_hand().with(Predicate::LastDrawnThisTurn),
        )],
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, ring)
        .permanent(P0, with_costs("Book", vec![], Effect::draw(1)))
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .build();
    let ring = s.find_on_battlefield_named(P0, "Ring").unwrap();
    let book = s.find_on_battlefield_named(P0, "Book").unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let discard = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, ring, 0, vec![], discard(cub)).is_err(),
        "no card drawn this turn"
    );
    let s = resolve_top(&activate(&s, P0, book, 0, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(activate(&s, P0, ring, 0, vec![], discard(cub)).is_err());
    let s = activate(&s, P0, ring, 0, vec![], discard(forest)).unwrap();
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Rules 118.8 / 701.21a: "as an additional cost, sacrifice all creatures
/// you control"; rule 608.2h: "the total power of the sacrificed
/// creatures" is as they last existed.
#[test]
fn sacrificing_all_creatures_as_a_cost_and_their_total_power() {
    let blast = CardDefinition::instant(OracleId::new("test-blast"), "Blast", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeAll(
            ObjectFilter::creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, blast)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Blast").unwrap();
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let s = resolve_top(&s);
    assert_eq!(
        s.player(P1).life,
        20 - 5 - 2,
        "5/5 and 2/2 as they last existed"
    );
}

/// Rule 400.7j: "the discarded card" of a cost is the card in the
/// graveyard, among the objects that paid the cost.
#[test]
fn the_card_discarded_for_a_cost() {
    let stockpile = with_costs(
        "Stockpile",
        vec![Cost::DiscardMatching(
            ObjectFilter::card_in_hand().with_type(CardType::Creature),
        )],
        Effect::If {
            condition: Condition::Matches {
                what: Objects::PaidForCost,
                filter: ObjectFilter::card_in_graveyard().subtype("Bear"),
            },
            then: Box::new(Effect::gain_life(3)),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, stockpile)
        .hand(P0, &[BEAR_CUB])
        .build();
    let id = s.find_on_battlefield_named(P0, "Stockpile").unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Discard(cub)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, id, 0, vec![], payment).unwrap());
    assert_eq!(s.player(P0).life, 23);
}

fn asked_cost(
    cost: ResolutionCost,
    targets: Vec<TargetSpec>,
    chosen: Vec<Target>,
    x: u32,
) -> GameState {
    let spell = CardDefinition::sorcery(OracleId::new("test-tithe"), "Tithe", "{X}").spell(
        targets,
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost,
            then: Some(Box::new(Effect::gain_life(5))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, x)
        .build();
    let card = s.find_in_hand_named(P0, "Tithe").unwrap();
    let chosen = chosen
        .into_iter()
        .map(|t| match t {
            Target::Unchosen => Target::Object(s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()),
            t => t,
        })
        .collect();
    let s = apply(
        &s,
        GameAction::cast(P0, card).targets(chosen).x(x).build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    resolve_top(&s)
}

fn pay_cost_asked(s: &GameState) -> ManaCost {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => mana.clone(),
        other => panic!("expected a cost, got {other:?}"),
    }
}

/// Rule 118.12: "unless [a player] pays {X}", X this spell's X (or any
/// computed amount): that much generic mana.
#[test]
fn a_resolution_cost_of_computed_generic_mana() {
    let s = asked_cost(
        ResolutionCost::ManaAmount { amount: Amount::X },
        vec![],
        vec![],
        3,
    );
    assert_eq!(pay_cost_asked(&s), ManaCost::parse("{3}").unwrap());
}

/// Rules 107.3 / 106.4: "you may pay {X}{R}": the mana named in the payment is
/// what pays, so X can be less than what's floating.
#[test]
fn x_paid_as_an_effect_resolves_is_the_mana_named() {
    let spell = CardDefinition::sorcery(OracleId::new("test-tithe"), "Tithe", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{X}{R}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            })),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Tithe").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let paying = |units: Vec<usize>| {
        let payment = Some(Payment::from_pool().with_pool(units));
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment,
            },
            &ApplyFlags::NONE,
        )
    };
    let paid = paying(vec![0, 1, 3]).unwrap();
    assert_eq!(paid.player(P0).life, 22);
    assert_eq!(paid.player(P0).mana_pool.total(), 1);
    assert_eq!(paying(vec![3]).unwrap().player(P0).life, 20);
    for wrong in [vec![0, 1], vec![0, 0, 3], vec![3, 9]] {
        assert!(paying(wrong.clone()).is_err(), "{wrong:?}");
    }
}

/// Rules 118.12 / 118.7a: "pay its mana cost reduced by {2}": the object's
/// mana cost, less generic mana only.
#[test]
fn a_resolution_cost_of_an_objects_reduced_mana_cost() {
    let s = asked_cost(
        ResolutionCost::ManaCostOf {
            of: Objects::Target(0),
            reduced_by: 2,
        },
        vec![TargetSpec::creature()],
        vec![Target::Unchosen],
        0,
    );
    assert_eq!(pay_cost_asked(&s), ManaCost::parse("{1}{W}{W}").unwrap());
}

/// Rules 118.12 / 701.9a: "unless you discard a creature card": only a
/// matching card may pay it.
#[test]
fn a_resolution_cost_of_discarding_a_matching_card() {
    let s = asked_cost(
        ResolutionCost::DiscardMatching {
            filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
        },
        vec![],
        vec![],
        0,
    );
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::SacrificeOrDiscard { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![cub]),
        other => panic!("expected a discard, got {other:?}"),
    }
}

/// Rule 601.2f: "spells your opponents cast that target this creature cost
/// {N} more" is judged with the chosen targets (601.2c): each such ability
/// of each permanent targeted adds to the total cost.
#[test]
fn a_cost_increase_for_targeting_this_uses_the_chosen_targets() {
    let taxing = |name: &str| {
        CardDefinition::creature(
            OracleId::new(format!("test-{name}")),
            name,
            "{0}",
            &[],
            1,
            5,
        )
        .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
            casters: Who::Opponent,
            amount: 1,
        }))
    };
    let zap = CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![]),
    );
    let base = Scenario::new()
        .active_player(P1)
        .permanent(P0, taxing("Warden"))
        .permanent(P0, taxing("Keeper"))
        .card_in_hand(P1, zap)
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let warden = base.find_on_battlefield_named(P0, "Warden").unwrap();
    let keeper = base.find_on_battlefield_named(P0, "Keeper").unwrap();
    let card = base.find_in_hand_named(P1, "Zap").unwrap();
    let zap = |targets: Vec<Target>| cast_from(&base, P1, card, targets, Payment::from_pool());
    assert!(
        zap(vec![Target::Object(warden), Target::Unchosen]).is_ok(),
        "{{1}}{{R}} for one"
    );
    assert!(
        zap(vec![Target::Object(warden), Target::Object(keeper)]).is_err(),
        "{{2}}{{R}} for two"
    );
}

/// Rules 702.33a / 118.8: "Kicker—Return a land you control to its owner's
/// hand": kicked, the land named in the payment returns; a return named
/// without kicking (nothing asks for it) is refused.
#[test]
fn kicker_that_returns_a_land() {
    let spell = CardDefinition::sorcery(OracleId::new("test-return-kicker"), "Test", "{0}")
        .with_ability(Ability::kicker_with(vec![Cost::return_permanent(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )]))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, Effect::draw(2), Effect::draw(1)),
        );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, spell)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let card = s.find_in_hand_named(P0, "Test").unwrap();
    let cast_with = |additional: Vec<AdditionalCost>| {
        cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                additional,
                ..Payment::default()
            },
        )
    };
    assert!(
        cast_with(vec![AdditionalCost::Return(forest)]).is_err(),
        "not kicked: nothing to return"
    );
    assert!(
        cast_with(vec![AdditionalCost::Kicker { times: 1 }]).is_err(),
        "kicked: a land to return"
    );
    let s = resolve_top(
        &cast_with(vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Return(forest),
        ])
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 3, "the Forest and two cards");
}

/// "{0}: You may pay {1} and exile two cards from your graveyard. If you
/// do, draw a card."
fn exhumer() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-exhumer"), "Test Exhumer", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: ManaCost::parse("{1}").unwrap(),
                    count: 2,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        ),
    )
}

fn exhumed(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .permanent(P0, exhumer())
        .graveyard(P0, graveyard)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Exhumer").unwrap();
    resolve_top(&activate(&s, P0, me, 0, vec![], Payment::default()).unwrap())
}

/// Rules 118.12 / 118.3: a resolution cost of mana and exiling cards from
/// the graveyard: both are paid together, with the cards named in the
/// payment; with too few cards it can't be paid.
#[test]
fn paying_mana_and_exiling_cards_from_the_graveyard() {
    let s = exhumed(&[FOREST, SHOCK, OPT]);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let exiling = |ids: Vec<ObjectId>| Payment {
        additional: ids.into_iter().map(AdditionalCost::Exile).collect(),
        ..Payment::from_pool()
    };
    for bad in [vec![forest], vec![forest, forest]] {
        assert!(
            apply(
                &s,
                GameAction::PayCost {
                    player: P0,
                    payment: Some(exiling(bad)),
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "two different cards from the graveyard"
        );
    }
    let paid = pay(&s, P0, Some(exiling(vec![forest, shock])));
    assert_eq!(paid.player(P0).hand.len(), 1);
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    assert_eq!(paid.player(P0).graveyard.len(), 1);
    assert_eq!(paid.exile.len(), 2);
    let declined = pay(&s, P0, None);
    assert!(declined.player(P0).hand.is_empty());
    assert_eq!(declined.player(P0).graveyard.len(), 3);
    // One card in the graveyard: the cost can't be paid (nothing is asked).
    let s = exhumed(&[FOREST]);
    assert!(s.pending.is_none());
    assert!(s.player(P0).hand.is_empty());
}

/// Rules 107.3a / 602.2b: an X in an activation cost that only a
/// sacrifice's filter names ("Sacrifice a creature you control with mana
/// value X") is announced as the ability is activated, and both the cost's
/// filter and the target's ("with mana value X plus 1") read it. Sidisi,
/// Regent of the Mire is the vehicle.
#[test]
fn x_in_an_activation_costs_filter_is_the_announced_value() {
    let three = CardDefinition::creature(
        OracleId::new("test-three"),
        "Three Drop",
        "{2}{B}",
        &[],
        3,
        3,
    );
    let four =
        CardDefinition::creature(OracleId::new("test-four"), "Four Drop", "{3}{B}", &[], 4, 4);
    let s = Scenario::new()
        .battlefield(P0, &[SIDISI_REGENT_OF_THE_MIRE, BEAR_CUB])
        .card_in_graveyard(P0, three)
        .card_in_graveyard(P0, four)
        .build();
    let sidisi = s
        .find_on_battlefield(P0, &SIDISI_REGENT_OF_THE_MIRE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let three = s.find_in_graveyard_named(P0, "Three Drop").unwrap();
    let four = s.find_in_graveyard_named(P0, "Four Drop").unwrap();
    let sacrificing = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::from_pool()
    };
    let with = |target: ObjectId, sacrificed: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            sidisi,
            0,
            vec![Target::Object(target)],
            sacrificing(sacrificed),
            x,
        )
    };
    // X = 3: the Bear Cub (mana value 2) can't be sacrificed for it.
    assert!(matches!(
        with(four, bear, 3),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    // X = 2: a mana value 4 card isn't X plus 1.
    assert!(matches!(
        with(four, bear, 2),
        Err(InvalidAction::IllegalTarget { .. })
    ));
    // Sidisi itself can't be sacrificed ("other than Sidisi").
    assert!(with(three, sidisi, 2).is_err());
    let s = resolve_top(&with(three, bear, 2).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield_named(P0, "Three Drop").is_some());
}

/// Rules 601.2f / 118.7a / 107.3b: a reduction of generic mana reduces
/// the X in a spell's total cost too (X is generic mana once its value is
/// chosen); the spell's X stays the value chosen.
#[test]
fn a_cost_reduction_reduces_the_x_in_a_spells_cost() {
    let surge = CardDefinition::instant(OracleId::new("test-surge"), "Surge", "{X}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(ObjectFilter::creature().you_control()),
            condition: None,
        })
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .card_in_hand(P0, surge)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let surge = s.find_in_hand_named(P0, "Surge").unwrap();
    let cast_x = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, surge)
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // X = 4 costs {2}{U} after the two creatures' {2}: one more than the pool.
    assert!(cast_x(4).is_err());
    // X = 3 costs {1}{U}.
    let s = resolve_top(&cast_x(3).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rules 602.2b / 601.2f: "this ability costs {1} more to activate for each
/// card in your hand": counted as it's activated, for its controller, and
/// added before a reduction applies.
#[test]
fn rule_601_2f_an_activated_ability_that_costs_more() {
    let stone = |less: i32| {
        CardDefinition::artifact(OracleId::new("test-stone"), "Stone", "{1}").with_ability(
            Ability::Activated(ActivatedAbility {
                costs_more: Some(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    what: Aggregate::Count,
                }),
                costs_less: Some(Amount::Fixed(less)),
                ..ActivatedAbility::new(
                    vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                    vec![],
                    Effect::gain_life(1),
                )
            }),
        )
    };
    for (hand, less, mana, enough) in [
        (0, 0, 1, true),
        (2, 0, 2, false),
        (2, 0, 3, true),
        // {1} and {2} more, then {2} less.
        (2, 2, 0, false),
        (2, 2, 1, true),
    ] {
        let s = Scenario::new()
            .permanent(P0, stone(less))
            .hand(P0, &vec![BEAR_CUB; hand])
            .hand(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Colorless, mana)
            .build();
        let stone = s.find_on_battlefield_named(P0, "Stone").unwrap();
        let r = activate(&s, P0, stone, 0, vec![], Payment::from_pool());
        assert_eq!(
            r.is_ok(),
            enough,
            "{hand} in hand, {less} less, {mana} mana"
        );
        if let Ok(s) = r {
            assert_eq!(s.player(P0).mana_pool.total(), 0);
            assert_eq!(resolve_top(&s).player(P0).life, 21);
        }
    }
}

/// Rules 602.2b / 601.2f / 118.7a: an activated ability's reduction
/// reduces the X in its cost too.
#[test]
fn a_cost_reduction_reduces_the_x_in_an_abilitys_cost() {
    let well = CardDefinition::artifact(OracleId::new("test-well"), "Well", "{1}").with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::Fixed(2)),
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{X}").unwrap())],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
        }),
    );
    let s = Scenario::new()
        .permanent(P0, well)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let well = s.find_on_battlefield_named(P0, "Well").unwrap();
    let s = resolve_top(&activate_x(&s, P0, well, 0, vec![], Payment::from_pool(), 3).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// P0's precombat main phase of turn `turn`.
fn main_phase_of(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    })
}

/// Rules 701.43 / 701.43a / 602.2b: "{T}, Exert this creature: ..." as a cost: the
/// creature doesn't untap during its controller's next untap step, even if
/// the ability is countered (the cost was paid); it untaps in the one
/// after.
#[test]
fn exerting_as_a_cost_skips_the_next_untap_step() {
    let exerter =
        CardDefinition::creature(OracleId::new("test-exerter"), "Exerter", "{0}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![Cost::Tap, Cost::ExertThis],
                vec![],
                Effect::gain_life(1),
            ));
    let s = Scenario::new()
        .permanent(P0, exerter)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let exerter = s.find_on_battlefield_named(P0, "Exerter").unwrap();
    let s = activate(&s, P0, exerter, 0, vec![], Payment::default()).unwrap();
    // Countered: the cost was paid all the same.
    let s = Scenario::new().permanent(P1, counter_ability()).add_to(&s);
    let s = act(&s, GameAction::pass(P0));
    let stifle = s.find_on_battlefield_named(P1, "Stifler").unwrap();
    let ability = s.stack[0].ability_id.unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P1,
            stifle,
            0,
            vec![Target::Object(ability)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20, "countered");
    let s = main_phase_of(&s, 3);
    assert!(s.object(exerter).unwrap().tapped, "exerted: not untapped");
    let s = main_phase_of(&s, 5);
    assert!(!s.object(exerter).unwrap().tapped);
}

/// Rules 701.21a / 118.3 / 605.1a / 106.4: "{T}, Sacrifice one or more
/// artifacts: Choose a color. Target player adds three mana of the chosen
/// color for each artifact sacrificed this way." At least one, artifacts
/// only, itself included; it targets, so it uses the stack; its controller
/// chooses the color and the target player gets the mana.
#[test]
fn sacrificing_one_or_more_for_mana_a_target_player_adds() {
    let lotus = CardDefinition::artifact(OracleId::new("test-lotus"), "Lotus", "{6}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_any_number(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    1,
                ),
            ],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::produce(ManaProduce::ChosenColor {
                        count: Amount::Scaled(
                            Box::new(Amount::Aggregate {
                                over: Objects::PaidForCost,
                                what: Aggregate::Count,
                            }),
                            3,
                        ),
                    })),
                },
            ]),
        ),
    );
    let rock = CardDefinition::artifact(OracleId::new("test-rock"), "Rock", "{1}");
    let s = Scenario::new()
        .permanent(P0, lotus)
        .permanent(P0, rock)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let lotus = s.find_on_battlefield_named(P0, "Lotus").unwrap();
    let rock = s.find_on_battlefield_named(P0, "Rock").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    let target = vec![Target::Player(P1)];
    assert!(activate(&s, P0, lotus, 0, target.clone(), sacrificing(&[])).is_err());
    assert!(activate(&s, P0, lotus, 0, target.clone(), sacrificing(&[bear])).is_err());
    let s = activate(&s, P0, lotus, 0, target, sacrificing(&[lotus, rock])).unwrap();
    assert_eq!(s.stack.len(), 1, "it targets: not a mana ability");
    assert!(
        s.find_in_graveyard(P0, &OracleId::new("test-rock"))
            .is_some()
    );
    let s = resolve_top(&s);
    // Its controller chooses the color (red is the fourth of WUBRG).
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice { player, choice: EffectChoice::Color, .. }) if *player == P0
    ));
    let s = option(&s, P0, 3);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Red), 6);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// "{0}: Counter target activated ability."
fn counter_ability() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-stifler"), "Stifler", "{0}").with_ability(
        Ability::activated(
            vec![],
            vec![TargetSpec::with_filter(TargetFilter::stack_ability(
                ControllerFilter::Any,
            ))],
            Effect::counter(0),
        ),
    )
}

/// Rules 701.43b-c: a permanent can be exerted while tapped or already
/// exerted; exerting it twice still ends at the same untap step.
#[test]
fn a_permanent_can_be_exerted_while_tapped_or_exerted() {
    let exerter =
        CardDefinition::creature(OracleId::new("test-exerter"), "Exerter", "{0}", &[], 1, 1)
            .with_ability(Ability::activated(
                vec![Cost::ExertThis],
                vec![],
                Effect::gain_life(1),
            ));
    let s = Scenario::new()
        .permanent_tapped(P0, exerter)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let exerter = s.find_on_battlefield_named(P0, "Exerter").unwrap();
    let s = resolve_top(&activate(&s, P0, exerter, 0, vec![], Payment::default()).unwrap());
    let s = resolve_top(&activate(&s, P0, exerter, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    let s = main_phase_of(&s, 3);
    assert!(s.object(exerter).unwrap().tapped);
    let s = main_phase_of(&s, 5);
    assert!(!s.object(exerter).unwrap().tapped);
}

/// Rules 601.2b / 601.2f / 118.7a: "As an additional cost to cast this
/// spell, you may sacrifice any number of nonland permanents. This spell
/// costs {1} less to cast for each permanent sacrificed this way": the
/// sacrifices announced with the payment reduce the total cost they're part
/// of; none may be sacrificed, but not a land.
#[test]
fn sacrificing_any_number_reduces_the_cost_by_each() {
    let viper = || {
        CardDefinition::sorcery(OracleId::new("test-viper"), "Test Viper", "{5}")
            .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .you_control(),
                0,
            )))
            .with_ability(Ability::CostsLessBy(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }))
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .card_in_hand(P0, viper())
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Viper").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::from_pool()
    };
    let two = cast_from(&s, P0, card, vec![], sacrificing(&[cub, lions])).unwrap();
    assert_eq!(two.player(P0).mana_pool.total(), 2, "{{5}} less {{2}}");
    assert!(two.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(two.find_on_battlefield(P0, &SAVANNAH_LIONS).is_none());
    let none = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(none.player(P0).mana_pool.total(), 0);
    assert!(cast_from(&s, P0, card, vec![], sacrificing(&[forest])).is_err());
}

/// Rules 601.2c / 601.2f / 118.7a: the total cost is determined after the
/// targets are chosen, so "this spell costs {X} less to cast, where X is
/// that creature's power" sees the target: {5} less 4 for Serra Angel.
#[test]
fn a_cost_reduction_by_an_amount_sees_the_spells_target() {
    let card = CardDefinition::sorcery(OracleId::new("test-sizer"), "Test Sizer", "{5}")
        .with_ability(Ability::CostsLessBy(Amount::Quantity {
            of: Objects::Target(0),
            what: Quantity::Power,
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, card)
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let spell = s.find_in_hand_named(P0, "Test Sizer").unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 4, "{{5}} less {{4}}");
}

/// "As an additional cost to cast this spell, choose a creature you control
/// or reveal a creature card from your hand. [This] deals damage equal to
/// the power of the creature you chose or the card you revealed to target
/// creature."
fn emergence() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("Test Emergence"), "Test Emergence", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            count: 1,
            exile: false,
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::ChosenForCost,
                    what: Quantity::Power,
                },
            },
        )
}

/// Rules 701.4a / 601.2b / 608.2h: "choose a creature you control or reveal
/// a creature card from your hand" is beholding a creature; the spell
/// refers to the object beheld ("the creature you chose or the card you
/// revealed"), whether a card in hand or a permanent.
#[test]
fn a_spell_refers_to_the_object_beheld_for_its_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, emergence())
        .build();
    let spell = s.find_in_hand_named(P0, "Test Emergence").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let behold = |id| Payment {
        additional: vec![AdditionalCost::Behold(id)],
        ..Payment::default()
    };
    let none = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(giant)],
        Payment::default(),
    );
    assert!(none.is_err(), "the cost is required");
    // The revealed Grizzly Bears: 2 damage.
    let t = cast_from(&s, P0, spell, vec![Target::Object(giant)], behold(bears)).unwrap();
    let t = resolve_top(&t);
    assert_eq!(t.object(giant).unwrap().damage, 2);
    assert!(
        t.find_in_hand(P0, &GRIZZLY_BEARS).is_some(),
        "revealed, not moved"
    );
    // The chosen Llanowar Elves: 1 damage.
    let t = cast_from(&s, P0, spell, vec![Target::Object(giant)], behold(elves)).unwrap();
    let t = resolve_top(&t);
    assert_eq!(t.object(giant).unwrap().damage, 1);
}

/// Rules 118.3 / 602.2b: "Exile three cards from your graveyard" as a cost:
/// exactly three different cards from your graveyard, no fewer and no more.
#[test]
fn a_cost_of_exiling_exactly_n_cards() {
    let exiler = CardDefinition::artifact(OracleId::new("Test Three"), "Test Three", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::exile_cards(
                    ObjectFilter::card_in_graveyard().you_own(),
                    3,
                )],
                vec![],
                Effect::gain_life(3),
            )
            .with_text("Exile three cards from your graveyard: You gain 3 life."),
        );
    let s = Scenario::new()
        .permanent(P0, exiler)
        .graveyard(P0, &[BEAR_CUB, GRIZZLY_BEARS, LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .build();
    let exiler = s.find_on_battlefield_named(P0, "Test Three").unwrap();
    let ids: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let exiling = |ids: &[ObjectId]| {
        with_additional(ids.iter().map(|id| AdditionalCost::Exile(*id)).collect())
    };
    let try_with = |ids: &[ObjectId]| activate(&s, P0, exiler, 0, vec![], exiling(ids));
    assert!(try_with(&ids[..2]).is_err(), "too few");
    assert!(try_with(&ids[..4]).is_err(), "too many");
    assert!(
        try_with(&[ids[0], ids[0], ids[1]]).is_err(),
        "different cards"
    );
    assert!(
        try_with(&[ids[0], ids[1], lions]).is_err(),
        "your graveyard"
    );
    let s = resolve_top(&try_with(&ids[..3]).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 1);
    assert_eq!(s.player(P0).life, 23);
}

/// Rules 118.3, 701.21a, 201.2c: "Sacrifice three artifact tokens with
/// different names": exactly three different matching permanents, no two
/// sharing a name.
#[test]
fn sacrificing_permanents_with_different_names() {
    let font = CardDefinition::artifact(OracleId::new("test-font"), "Font", "{5}").with_ability(
        Ability::activated(
            vec![Cost::sacrifice_permanents(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(true),
                3,
                vec![Together::DifferentNames],
            )],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Sacrifice three artifact tokens with different names: You gain 3 life."),
    );
    let token = |id| cards::token(id).unwrap();
    let s = Scenario::new()
        .permanent(P0, font)
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .permanent(P0, token(&cards::token_ids::TREASURE))
        .permanent(P0, token(&cards::token_ids::CLUE))
        .permanent(P0, token(&cards::token_ids::FOOD))
        .battlefield(P0, &[ORNITHOPTER])
        .build();
    let font = s.find_on_battlefield_named(P0, "Font").unwrap();
    let named = |name: &str| -> Vec<ObjectId> {
        s.permanents()
            .filter(|o| o.card.name == name)
            .map(|o| o.id)
            .collect()
    };
    let (treasures, clue, food) = (
        named("Treasure Token"),
        named("Clue Token")[0],
        named("Food Token")[0],
    );
    let thopter = named("Ornithopter")[0];
    let sacrificing = |ids: &[ObjectId]| Payment {
        additional: ids
            .iter()
            .map(|id| AdditionalCost::Sacrifice(*id))
            .collect(),
        ..Payment::default()
    };
    let try_with = |ids: &[ObjectId]| activate(&s, P0, font, 0, vec![], sacrificing(ids));
    assert!(try_with(&[treasures[0], clue]).is_err(), "three");
    assert!(
        try_with(&[treasures[0], treasures[1], clue]).is_err(),
        "two share a name"
    );
    assert!(
        try_with(&[treasures[0], clue, thopter]).is_err(),
        "tokens only"
    );
    assert!(
        try_with(&[treasures[0], treasures[1], clue, food]).is_err(),
        "no more than three"
    );
    let s = resolve_top(&try_with(&[treasures[0], clue, food]).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.permanents().filter(|o| o.card.is_token).count(), 1);
}

/// An artifact with "{1}{G/P}: You gain 3 life."
fn phyrexian_activator() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-phyrexian"), "Phyrexian Font", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}{G/P}").unwrap())],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{1}{G/P}: You gain 3 life."),
    )
}

/// Rules 107.4f / 119.4 / 602.2b: a Phyrexian symbol in an activation cost
/// is paid with one mana of its color or 2 life (`Payment::phyrexian_life`);
/// life only while the player has that much.
#[test]
fn phyrexian_mana_in_an_activation_cost() {
    let position = |life: i32, green: u32| {
        Scenario::new()
            .permanent(P0, phyrexian_activator())
            .life(P0, life)
            .mana(P0, ManaType::Colorless, 1)
            .mana(P0, ManaType::Green, green)
            .build()
    };
    let paying = |life: u32| Payment {
        phyrexian_life: life,
        ..Payment::from_pool()
    };
    // With mana.
    let s = position(20, 1);
    let font = s.find_on_battlefield_named(P0, "Phyrexian Font").unwrap();
    let s = resolve_top(&activate(&s, P0, font, 0, vec![], paying(0)).unwrap());
    assert_eq!(s.player(P0).life, 23);
    // With 2 life.
    let s = position(20, 0);
    assert!(
        activate(&s, P0, font, 0, vec![], paying(0)).is_err(),
        "no green"
    );
    let s = activate(&s, P0, font, 0, vec![], paying(1)).unwrap();
    assert_eq!(s.player(P0).life, 18, "paid as it's activated");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    // Not with more life than the player has, nor for more symbols.
    let s = position(1, 0);
    assert!(activate(&s, P0, font, 0, vec![], paying(1)).is_err());
    let s = position(20, 0);
    assert!(activate(&s, P0, font, 0, vec![], paying(2)).is_err());
}

/// Rules 601.2b / 601.2f / 118.7a: "you may collect evidence 6. This spell
/// costs {2} less to cast if evidence was collected": the optional cost
/// is announced (601.2b) before the total cost is determined (601.2f), so
/// the reduction sees it.
#[test]
fn a_reduction_sees_the_optional_additional_cost_being_paid() {
    let bite = CardDefinition::sorcery(OracleId::new("test-bite"), "Bite", "{3}{G}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AdditionalCostPaid),
        })
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, bite)
        .graveyard(P0, &[MURDER, MURDER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bite = s.find_in_hand_named(P0, "Bite").unwrap();
    let ids = s.player(P0).graveyard.clone();
    // {3}{G} with two mana: only with evidence collected.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, bite)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let paying = Payment {
        additional: vec![
            AdditionalCost::OptionalCost,
            AdditionalCost::CollectEvidence(ids),
        ],
        ..Payment::default()
    };
    let s = act(&s, GameAction::cast(P0, bite).payment(paying).build());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(s.player(P0).graveyard.is_empty());
}

/// Rules 118.8b / 601.2f: "as an additional cost to cast this spell, you may
/// pay {2}{R}": that mana is part of the total cost, so lands tapped as it's
/// cast pay it and a reduction applies to it.
#[test]
fn optional_additional_mana_is_part_of_the_total_cost() {
    let spell = |less: u32| {
        let cost = ManaCost::parse("{2}{R}").unwrap();
        CardDefinition::instant(OracleId::new("test-optional"), "Optional", "{G}")
            .with_ability(Ability::OptionalAdditionalCost(Cost::Mana(cost)))
            .with_ability(Ability::CostsLess {
                amount: less,
                per: None,
                condition: Some(Condition::AdditionalCostPaid),
            })
            .spell(vec![], Effect::gain_life(1))
    };
    let tapped = |less: u32, lands: &[OracleId]| {
        let s = Scenario::new()
            .card_in_hand(P0, spell(less))
            .battlefield(P0, lands)
            .build();
        let card = s.find_in_hand_named(P0, "Optional").unwrap();
        let cast = GameAction::cast(P0, card)
            .payment(with_additional(vec![AdditionalCost::OptionalCost]))
            .build();
        let s = act(&s, queries::auto_payment(&s, &cast).ok()?);
        let tapped = |id: &&ObjectId| s.object(**id).unwrap().tapped;
        Some(s.battlefield.iter().filter(tapped).count())
    };
    assert_eq!(tapped(0, &[FOREST, FOREST, FOREST, MOUNTAIN]), Some(4));
    assert_eq!(tapped(0, &[FOREST, FOREST, MOUNTAIN]), None);
    assert_eq!(tapped(2, &[FOREST, FOREST, MOUNTAIN]), Some(2));
}

/// Rules 601.2b / 601.2h: whether the optional cost is paid is chosen before
/// it's paid, so a payment that lists the two the other way around is the
/// same: also where the game stops for a target as the spell is cast
/// (603.3d), and keeps the action to go on with.
#[test]
fn the_order_a_payment_lists_a_choice_and_its_cost_in_says_nothing() {
    let watcher =
        CardDefinition::creature(OracleId::new("test-watcher"), "Watcher", "{0}", &[], 1, 1)
            .with_ability(Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::player()],
                Effect::gain_life(1),
            ));
    let bite = CardDefinition::sorcery(OracleId::new("test-bite"), "Bite", "{0}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::sacrifice_permanents(
            ObjectFilter::creature(),
            1,
            vec![],
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, bite)
        .build();
    let bite = s.find_in_hand_named(P0, "Bite").unwrap();
    let watcher = s.find_on_battlefield_named(P0, "Watcher").unwrap();
    let cast = |additional: Vec<AdditionalCost>| {
        let paying = Payment {
            additional,
            ..Payment::default()
        };
        act(&s, GameAction::cast(P0, bite).payment(paying).build())
    };
    let sacrifice = AdditionalCost::Sacrifice(watcher);
    let asked = cast(vec![AdditionalCost::OptionalCost, sacrifice.clone()]);
    assert!(asked.pending.is_some(), "the trigger's target is asked");
    assert!(
        asked == cast(vec![sacrifice, AdditionalCost::OptionalCost]),
        "the same choices are the same state"
    );
}

/// Rule 601.2f: "this spell costs {W}{U} more to cast for each target
/// beyond the first": a colored cost increase, determined with the chosen
/// targets.
#[test]
fn a_colored_cost_increase_for_each_target_beyond_the_first() {
    let probe = CardDefinition::instant(OracleId::new("test-probe"), "Probe", "{W}{U}")
        .with_ability(Ability::CostsMoreMana {
            mana: ManaCost::parse("{W}{U}").unwrap(),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::player().any_number()],
            Effect::gain_life(1),
        );
    let s = Scenario::new()
        .card_in_hand(P0, probe)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let probe = s.find_in_hand_named(P0, "Probe").unwrap();
    let both = vec![Target::Player(P0), Target::Player(P1)];
    // {W}{U}{W}{U}: a second blue is missing (red can't pay it).
    assert!(
        apply(
            &s,
            GameAction::cast(P0, probe)
                .targets(both)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    // One target: {W}{U}.
    let s = act(
        &s,
        GameAction::cast(P0, probe)
            .targets(vec![Target::Player(P1)])
            .payment(Payment::from_pool())
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

/// Rules 602.2b / 601.2f / 118.7a: "Activated abilities of artifacts you
/// control cost {1} less to activate. This effect can't reduce the mana in
/// that cost to less than one mana": {2} becomes {1}, {1} and {W} stay,
/// {1}{W} becomes {W}; two such effects still leave one mana.
#[test]
fn an_activation_cost_reduction_that_leaves_one_mana() {
    let gadgeteer = || {
        CardDefinition::creature(
            OracleId::new("test-gadgeteer"),
            "Gadgeteer",
            "{2}{U}",
            &[],
            2,
            3,
        )
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_reduction(
                ObjectFilter::permanent()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .you_control(),
                Amount::Fixed(1),
            )
            .leaving_at_least(1),
        ))
    };
    let relic = |cost: &str| {
        CardDefinition::artifact(OracleId::new("test-relic"), "Relic", "{0}").with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
                vec![],
                Effect::gain_life(1),
            ),
        )
    };
    let pool_after = |cost: &str, gadgeteers: usize, mana: u32| {
        let mut sc = Scenario::new()
            .permanent(P0, relic(cost))
            .mana(P0, ManaType::White, mana);
        for _ in 0..gadgeteers {
            sc = sc.permanent(P0, gadgeteer());
        }
        let s = sc.build();
        let relic = s.find_on_battlefield_named(P0, "Relic").unwrap();
        activate(&s, P0, relic, 0, vec![], Payment::from_pool())
            .ok()
            .map(|s| s.player(P0).mana_pool.total())
    };
    assert_eq!(pool_after("{2}", 1, 3), Some(2), "two costs one");
    assert_eq!(pool_after("{1}", 1, 3), Some(2), "one stays");
    assert_eq!(pool_after("{W}", 1, 3), Some(2), "white stays");
    assert_eq!(
        pool_after("{1}{W}", 1, 3),
        Some(2),
        "one and white costs white"
    );
    assert_eq!(pool_after("{3}", 2, 3), Some(2), "three costs one with two");
    assert_eq!(
        pool_after("{2}", 2, 3),
        Some(2),
        "two still costs one with two"
    );
}

/// Rules 107.3a / 601.2b / 601.2d / 601.2h: a spell whose only X is in an
/// additional cost ("sacrifice an artifact or creature with mana value X")
/// announces X as it's cast; the cost is paid with that value and the
/// effect divides that many among its targets. The queries offer the X.
#[test]
fn x_in_a_spells_additional_cost_filter_is_announced() {
    let sacrifice = CardDefinition::sorcery(OracleId::new("test-offering"), "Offering", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .any_type(&[CardType::Artifact, CardType::Creature])
                .you_control()
                .mana_value_amount(Amount::X),
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature()).divided_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS, GIANT_SPIDER])
        .card_in_hand(P0, sacrifice)
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Offering").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();

    // The client is asked for X, and the cost lists the Bear Cub at X = 2.
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.has_x);
    assert_eq!(info.costs.len(), 1);
    assert_eq!(info.costs[0].candidates, vec![bear]);
    assert_eq!(info.costs[0].x_values, vec![2]);
    // The cast the queries find announces the sacrificed creature's X.
    let found = queries::cast_action(&s, card, false, None).expect("castable");
    assert!(
        matches!(found, GameAction::CastSpell { x: 2, .. }),
        "{found:?}"
    );
    assert!(queries::can_cast(&s, card, false, None));

    let cast_with = |targets: Vec<ObjectId>, x: u32| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.into_iter().map(Target::Object).collect())
                .x(x)
                .payment(Payment {
                    additional: vec![AdditionalCost::Sacrifice(bear)],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // X = 3: the Bear Cub (mana value 2) doesn't pay it.
    assert!(matches!(
        cast_with(vec![lions, lions, spider], 3),
        Err(InvalidAction::CannotPayCost { .. })
    ));
    // X = 2 is divided 1 + 1.
    let s = resolve_top(&cast_with(vec![lions, spider], 2).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
    let spider = s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap();
    assert_eq!(s.object(spider).unwrap().damage, 1);
}

/// Rules 107.3a / 601.2b: with no target naming X, the queries still find
/// the X that the sacrifice pays for.
#[test]
fn the_queries_find_the_x_an_additional_cost_names() {
    let insight = CardDefinition::sorcery(OracleId::new("test-insight"), "Insight", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature()
                .you_control()
                .mana_value_amount(Amount::X),
        )))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, insight)
        .unknown_library(P0, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Insight").unwrap();
    let found = queries::cast_action(&s, card, false, None).expect("castable");
    assert!(
        matches!(found, GameAction::CastSpell { x: 2, .. }),
        "{found:?}"
    );
    let s = resolve_top(&act(&s, found));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rules 107.3a / 602.2b / 118.3 / 202.3: "Exile one or more other
/// artifacts you control with total mana value X: Return target artifact
/// card with mana value X or less from your graveyard to the battlefield"
/// (Fabrication Foundry): X is announced, the exiled artifacts' mana values
/// add up to exactly X, and the target reads the same X.
#[test]
fn exile_artifacts_with_total_mana_value_x() {
    let artifact = |name: &str, cost: &str| {
        CardDefinition::artifact(OracleId::new(format!("test-{name}")), name, cost)
    };
    let foundry = artifact("Foundry", "{1}").with_ability(Ability::activated_sorcery(
        vec![
            Cost::Tap,
            Cost::ExileAnyNumber {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
                together: {
                    let mut t = vec![Together::AtLeast(Amount::Fixed(1))];
                    t.extend(Together::total_mana_value(Amount::X));
                    t
                },
            },
        ],
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_control()
                .max_mana_value_amount(Amount::X),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        },
    ));
    let s = Scenario::new()
        .permanent(P0, foundry)
        .permanent(P0, artifact("One", "{1}"))
        .permanent(P0, artifact("Two", "{2}"))
        .card_in_graveyard(P0, artifact("Three", "{3}"))
        .card_in_graveyard(P0, artifact("Four", "{4}"))
        .build();
    let foundry = s.find_on_battlefield_named(P0, "Foundry").unwrap();
    let one = s.find_on_battlefield_named(P0, "One").unwrap();
    let two = s.find_on_battlefield_named(P0, "Two").unwrap();
    let three = s.find_in_graveyard_named(P0, "Three").unwrap();
    let four = s.find_in_graveyard_named(P0, "Four").unwrap();
    let exile = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    };
    let go = |ids: &[ObjectId], target: ObjectId, x: u32| {
        activate_x(
            &s,
            P0,
            foundry,
            0,
            vec![Target::Object(target)],
            exile(ids),
            x,
        )
    };
    // Total 3, X = 3: the three-drop.
    let done = resolve_top(&go(&[one, two], three, 3).unwrap());
    assert!(done.find_on_battlefield_named(P0, "Three").is_some());
    // The total isn't X.
    assert!(go(&[one, two], three, 4).is_err());
    assert!(go(&[two], three, 3).is_err());
    // The target's mana value is more than X.
    assert!(go(&[one, two], four, 3).is_err());
    // Nothing exiled.
    assert!(go(&[], three, 0).is_err());

    // The client: X is announced first; the cost then lists the artifacts
    // with their mana values and the total they must reach.
    let info = queries::abilities(&s, foundry, Some(3));
    let ability = info
        .iter()
        .find(|a| a.kind == queries::AbilityKind::Activated)
        .unwrap();
    assert!(ability.has_x);
    let choice = &ability.costs[0];
    assert_eq!(choice.kind, queries::CostChoiceKind::ExileAny);
    assert_eq!(choice.mana_value, Some(3));
    let mut listed: Vec<(ObjectId, i32)> = choice
        .candidates
        .iter()
        .copied()
        .zip(choice.values.iter().copied())
        .collect();
    listed.sort();
    let mut expected = vec![(one, 1), (two, 2)];
    expected.sort();
    assert_eq!(listed, expected);
    // Its description reads like the cost: one or more, and the total the
    // mana values add up to (both bounds of 202.3's sum said once); no most.
    assert_eq!(
        choice.description,
        "exile 1 or more other artifacts you control with total mana value 3"
    );
    assert_eq!(choice.max, None);
}

/// Rules 118.12 / 118.3 / 701.26a: "You may tap two untapped artifacts
/// and/or creatures you control. If you do, draw a card" (Caparocti
/// Sunborn, Thousand Moons Smithy): its controller chooses whether to pay
/// and which to tap; with too few, nothing is asked and nothing happens.
#[test]
fn may_tap_untapped_permanents_as_it_resolves() {
    let spell = || {
        CardDefinition::sorcery(OracleId::new("test-tapper"), "Tapper", "{0}").spell(
            vec![],
            Effect::if_you_tap(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    ObjectFilter::creature(),
                ]),
                2,
                Effect::draw(1),
            ),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, spell())
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let card = s.find_in_hand_named(P0, "Tapper").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cast = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    // Declining.
    let declined = option(&cast, P0, 0);
    assert_eq!(declined.player(P0).hand.len(), 0);
    assert!(!declined.object(cub).unwrap().tapped);
    // Paying: two of the three.
    let paying = option(&cast, P0, 1);
    let paid = choose(&paying, P0, vec![cub, lions]);
    assert!(paid.object(cub).unwrap().tapped && paid.object(lions).unwrap().tapped);
    assert!(!paid.object(bears).unwrap().tapped);
    assert_eq!(paid.player(P0).hand.len(), 1);
    // With one untapped creature it can't be paid: nothing is asked.
    let few = Scenario::new()
        .card_in_hand(P0, spell())
        .battlefield(P0, &[BEAR_CUB])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let card = few.find_in_hand_named(P0, "Tapper").unwrap();
    let done = resolve_top(&cast_from(&few, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(done.pending.is_none());
    assert_eq!(done.player(P0).hand.len(), 0);
}

/// Rules 118.8 / 701.9a / 119.4: "As an additional cost to cast this
/// spell, discard a card or pay 3 life" (Bitter Triumph): one of the two,
/// named in the payment; life only with at least that much.
#[test]
fn discard_a_card_or_pay_life() {
    let triumph = || {
        CardDefinition::instant(OracleId::new("test-triumph"), "Triumph", "{0}")
            .with_ability(Ability::AdditionalCost(Cost::DiscardOrLife {
                filter: ObjectFilter::card_in_hand(),
                life: 3,
            }))
            .spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            )
    };
    let build = |life: i32| {
        Scenario::new()
            .card_in_hand(P0, triumph())
            .hand(P0, &[SHOCK])
            .battlefield(P1, &[BEAR_CUB])
            .life(P0, life)
            .build()
    };
    let s = build(20);
    let card = s.find_in_hand_named(P0, "Triumph").unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast = |s: &GameState, additional: Vec<AdditionalCost>| {
        cast_from(
            s,
            P0,
            card,
            vec![Target::Object(bear)],
            Payment {
                additional,
                ..Payment::default()
            },
        )
    };
    // Discarding.
    let done = resolve_top(&cast(&s, vec![AdditionalCost::Discard(shock)]).unwrap());
    assert!(done.find_in_graveyard(P0, &SHOCK).is_some());
    assert_eq!(done.player(P0).life, 20);
    assert!(done.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // Paying life.
    let done = cast(&s, vec![AdditionalCost::PayLife]).unwrap();
    assert_eq!(done.player(P0).life, 17);
    assert!(done.find_in_hand(P0, &SHOCK).is_some());
    // Neither, or both.
    assert!(cast(&s, vec![]).is_err());
    assert!(
        cast(
            &s,
            vec![AdditionalCost::Discard(shock), AdditionalCost::PayLife]
        )
        .is_err()
    );
    // Rule 119.4: not with less life than that.
    let poor = build(2);
    assert!(cast(&poor, vec![AdditionalCost::PayLife]).is_err());
    assert!(cast(&poor, vec![AdditionalCost::Discard(shock)]).is_ok());
    // The client is asked for one or the other.
    let info = queries::cast_info(&s, card, false).unwrap();
    let choice = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::DiscardOrLife)
        .expect("offered");
    assert_eq!(choice.candidates, vec![shock]);
    assert_eq!(choice.life, Some(3));
}

/// Rules 602.2b / 118.8: "Equip—Pay {3} or discard a card" (Bloodthorn
/// Flail): an activation cost with a choice; with no card named, the {3}
/// is part of what's paid to activate it.
#[test]
fn an_activation_cost_of_pay_mana_or_discard() {
    let flail = CardDefinition::artifact(OracleId::new("test-flail"), "Flail", "{B}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip_with(
            vec![Cost::DiscardOrPay {
                filter: ObjectFilter::card_in_hand(),
                mana: ManaCost::parse("{3}").unwrap(),
            }],
            "Pay {3} or discard a card",
            false,
        ));
    let s = Scenario::new()
        .permanent(P0, flail)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let flail = s.find_on_battlefield_named(P0, "Flail").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let equip = |s: &GameState, payment: Payment| {
        activate(s, P0, flail, 0, vec![Target::Object(bear)], payment)
    };
    // No card and no mana: it can't be paid.
    assert!(equip(&s, Payment::default()).is_err());
    // Discarding.
    let done = resolve_top(
        &equip(
            &s,
            Payment {
                additional: vec![AdditionalCost::Discard(shock)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(done.object(flail).unwrap().attached_to, Some(bear));
    assert!(done.find_in_graveyard(P0, &SHOCK).is_some());
    // Paying {3}.
    let rich = Scenario::new().mana(P0, ManaType::Black, 3).add_to(&s);
    let done = resolve_top(&equip(&rich, Payment::default()).unwrap());
    assert_eq!(done.object(flail).unwrap().attached_to, Some(bear));
    assert_eq!(done.player(P0).mana_pool.get(ManaType::Black), 0);
    assert!(done.find_in_hand(P0, &SHOCK).is_some());
    // The client is offered the choice.
    let info = queries::abilities(&s, flail, None);
    let ability = info
        .iter()
        .find(|a| a.kind == queries::AbilityKind::Activated)
        .unwrap();
    assert_eq!(ability.costs[0].kind, queries::CostChoiceKind::DiscardOrPay);
    assert_eq!(ability.costs[0].mana.as_deref(), Some("{3}"));
}

/// Rule 107.3h: paying the mana cost of a spell on the stack, X is the
/// value chosen as it was cast; the same card's cost anywhere else has X 0
/// (107.3g).
#[test]
fn paying_a_spells_mana_cost_uses_its_x() {
    let blaze = CardDefinition::sorcery(OracleId::new("test-blaze"), "Test Blaze", "{X}{R}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::X,
        },
    );
    let tax = CardDefinition::instant(OracleId::new("test-tax"), "Test Tax", "{0}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::ManaCostOf {
                of: Objects::Target(0),
                reduced_by: 0,
            },
            then: None,
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 3)
        .card_in_hand(P0, blaze)
        .card_in_hand(P0, tax)
        .build();
    let in_hand = |name: &str| {
        *s.player(P0)
            .hand
            .iter()
            .find(|id| s.object(**id).unwrap().card.name == name)
            .unwrap()
    };
    let (blaze, tax) = (in_hand("Test Blaze"), in_hand("Test Tax"));
    let s = act(
        &s,
        GameAction::cast(P0, blaze)
            .x(2)
            .payment(Payment::from_pool())
            .build(),
    );
    let spell = spell_at(&s, 0);
    let s = cast_from(
        &s,
        P0,
        tax,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::PayCost { mana, .. },
            ..
        }) => assert_eq!(mana.to_string(), "{2}{R}", "X is 2"),
        other => panic!("expected a pay-cost decision, got {other:?}"),
    }
}

fn life_for_white(name: &str) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new(format!("test-{name}")), name, "{0}").with_ability(
        Ability::Static(StaticAbility::OptionalLifeForReduction {
            spells: ObjectFilter::spell()
                .any_type(&CardType::PERMANENT_TYPES)
                .color(Color::White),
            life: 2,
            mana: ManaCost::parse("{W}").unwrap(),
        }),
    )
}

fn white_creature(cost: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-white-bear"),
        "White Bear",
        cost,
        &["Bear"],
        2,
        2,
    )
}

/// Casts White Bear with `mana` white mana in the pool, naming
/// `life_for` (the permanents named by their names) whose optional life
/// cost is paid.
fn cast_white_bear(
    cost: &str,
    offers: &[&str],
    white: u32,
    colorless: u32,
    life_for: &[&str],
) -> Result<GameState, InvalidAction> {
    let mut b = Scenario::new().card_in_hand(P0, white_creature(cost));
    for name in offers {
        b = b.permanent(P0, life_for_white(name));
    }
    let s = b
        .mana(P0, ManaType::White, white)
        .mana(P0, ManaType::Colorless, colorless)
        .build();
    let card = s.find_in_hand_named(P0, "White Bear").unwrap();
    let additional = life_for
        .iter()
        .map(|n| AdditionalCost::LifeForReduction(s.find_on_battlefield_named(P0, n).unwrap()))
        .collect();
    cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            additional,
            ..Payment::from_pool()
        },
    )
}

/// Rules 118.8 / 601.2b / 601.2f / 118.7: "as an additional cost to cast
/// white permanent spells, you may pay 2 life. Those spells cost {W} less
/// to cast if you paid life this way": paying the life takes {W} off; each
/// permanent offering it is paid separately (two take {W}{W} off), each at
/// most once; not paying it changes nothing.
#[test]
fn an_optional_life_cost_reduces_the_colored_mana() {
    assert!(cast_white_bear("{1}{W}{W}", &["Faith"], 1, 1, &[]).is_err());
    let s = cast_white_bear("{1}{W}{W}", &["Faith"], 1, 1, &["Faith"]).unwrap();
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.player(P0).mana_pool.total(), 0);

    let s = cast_white_bear("{1}{W}{W}", &["Faith", "Hope"], 0, 1, &["Faith", "Hope"]).unwrap();
    assert_eq!(s.player(P0).life, 16, "2 life for each");
    assert!(
        cast_white_bear("{1}{W}{W}", &["Faith"], 0, 1, &["Faith", "Faith"]).is_err(),
        "one permanent's cost is paid once"
    );
    // Without paying, the full cost.
    let s = cast_white_bear("{1}{W}{W}", &["Faith"], 2, 1, &[]).unwrap();
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 118.7 / 601.2f: "this effect reduces only the amount of white
/// mana you pay": with no white left in the cost, paying the life reduces
/// nothing (never generic mana); a hybrid symbol with white counts as
/// white (118.7e).
#[test]
fn an_optional_life_cost_reduces_only_that_color() {
    let s = cast_white_bear("{2}{W}", &["Faith", "Hope"], 0, 2, &["Faith"]).unwrap();
    assert_eq!(s.player(P0).life, 18, "{{2}}{{W}} less {{W}} is {{2}}");
    assert!(
        cast_white_bear("{2}{W}", &["Faith", "Hope"], 0, 1, &["Faith", "Hope"]).is_err(),
        "the second {{W}} doesn't come off the generic mana"
    );
    let s = cast_white_bear("{2}{W}", &["Faith", "Hope"], 0, 2, &["Faith", "Hope"]).unwrap();
    assert_eq!(s.player(P0).life, 16, "the life can still be paid");
    let s = cast_white_bear("{2}{W/U}", &["Faith"], 0, 2, &["Faith"]).unwrap();
    assert_eq!(
        s.player(P0).life,
        18,
        "the hybrid symbol's white half came off"
    );
}

/// Rules 118.8 / 601.2b: the optional cost applies only to the spells it
/// names (a nonwhite spell can't pay it), and a client is told which
/// permanents offer it (`CastInfo::life_for_reduction`).
#[test]
fn an_optional_life_cost_only_for_matching_spells() {
    let s = Scenario::new()
        .card_in_hand(P0, white_creature("{1}{W}{W}"))
        .permanent(P0, life_for_white("Faith"))
        .build();
    let card = s.find_in_hand_named(P0, "White Bear").unwrap();
    let faith = s.find_on_battlefield_named(P0, "Faith").unwrap();
    let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
    assert_eq!(info.life_for_reduction.len(), 1);
    assert_eq!(info.life_for_reduction[0].source, faith);
    assert_eq!(info.life_for_reduction[0].life, 2);
    assert_eq!(info.life_for_reduction[0].reduces, "{W}");

    let blue = CardDefinition::creature(
        OracleId::new("test-blue"),
        "Blue Bear",
        "{1}{U}",
        &["Bear"],
        2,
        2,
    );
    let s = Scenario::new()
        .card_in_hand(P0, blue)
        .permanent(P0, life_for_white("Faith"))
        .mana(P0, ManaType::Blue, 2)
        .build();
    let card = s.find_in_hand_named(P0, "Blue Bear").unwrap();
    let faith = s.find_on_battlefield_named(P0, "Faith").unwrap();
    assert!(
        mtg_engine::queries::cast_info(&s, card, false)
            .unwrap()
            .life_for_reduction
            .is_empty()
    );
    let named = Payment {
        additional: vec![AdditionalCost::LifeForReduction(faith)],
        ..Payment::from_pool()
    };
    assert!(cast_from(&s, P0, card, vec![], named).is_err());
}

/// Rules 113.1b / 601.2f: an ability given to "that player" ("spells they
/// cast this turn cost {2} more"): "you" in it is that player, so their
/// spells cost more and the controller's don't.
#[test]
fn a_player_ability_given_to_another_player() {
    let curse = CardDefinition::instant(OracleId::new("test-tax-them"), "Tax Them", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::grant_player_abilities_to(
            PlayerRef::Target(0),
            vec![Ability::Static(StaticAbility::CostIncrease {
                spells: ObjectFilter::spell().you_control(),
                amount: 2,
            })],
        ),
    );
    let board = |p1_mana: u32| {
        let s = Scenario::new()
            .card_in_hand(P0, curse.clone())
            .hand(P0, &[OPT])
            .hand(P1, &[OPT])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Blue, p1_mana)
            .build();
        let card = s.find_in_hand_named(P0, "Tax Them").unwrap();
        resolve_top(
            &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
        )
    };
    let s = board(1);
    // The controller's spells cost the same.
    assert!(try_cast(&s, P0, &OPT, vec![], Payment::from_pool()).is_ok());
    // The target player's cost {2} more.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(try_cast(&s, P1, &OPT, vec![], Payment::from_pool()).is_err());
    let s = apply(&board(3), GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(try_cast(&s, P1, &OPT, vec![], Payment::from_pool()).is_ok());
}

// ----- Costs naming any number of objects (601.2b, 118.3) ----------------

/// Rules 601.2b / 601.2f / 118.7a: "you may exile any number of white cards
/// from your hand. This spell costs {2} less for each card exiled this
/// way" (March of Otherworldly Light): white cards in hand, never the spell
/// itself (601.2a: it's on the stack); the reduction cuts the X chosen too,
/// never the {W}.
#[test]
fn exiling_cards_from_hand_reduces_the_total_cost_x_included() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                MARCH_OF_OTHERWORLDLY_LIGHT,
                SAVANNAH_LIONS,
                PACIFISM,
                LIGHTNING_BOLT,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .build();
    let march = s.find_in_hand(P0, &MARCH_OF_OTHERWORLDLY_LIGHT).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let pacifism = s.find_in_hand(P0, &PACIFISM).unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cast_exiling = |exiled: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, march)
                .targets(vec![Target::Object(bears)])
                .x(4)
                .payment(Payment {
                    additional: exiled.iter().map(|c| AdditionalCost::Exile(*c)).collect(),
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_exiling(&[lions]).is_err(), "{{4}}{{W}} less {{2}}");
    assert!(
        cast_exiling(&[lions, bolt]).is_err(),
        "the Bolt isn't white"
    );
    assert!(
        cast_exiling(&[lions, march]).is_err(),
        "not the spell itself"
    );
    let s = resolve_top(&cast_exiling(&[lions, pacifism]).unwrap());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    exiled(&s, &SAVANNAH_LIONS);
    exiled(&s, &PACIFISM);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

/// Rules 601.2b / 601.2f / 118.3: "you may tap any number of untapped
/// creatures you control. This spell costs {1} less for each creature
/// tapped this way" (Explosive Singularity): untapped creatures, each once;
/// none at all is fine.
#[test]
fn tapping_any_number_of_creatures_reduces_the_total_cost() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_SINGULARITY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .battlefield_tapped(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let tapping = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::from_pool()
    };
    let target = vec![Target::Player(P1)];
    assert!(
        try_cast(
            &s,
            P0,
            &EXPLOSIVE_SINGULARITY,
            target.clone(),
            tapping(vec![bears])
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &EXPLOSIVE_SINGULARITY,
            target.clone(),
            tapping(vec![bears, elves])
        )
        .is_err(),
        "already tapped"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &EXPLOSIVE_SINGULARITY,
            target.clone(),
            tapping(vec![bears, bears])
        )
        .is_err(),
        "each once"
    );
    let s = cast(
        &s,
        P0,
        &EXPLOSIVE_SINGULARITY,
        target,
        tapping(vec![bears, cub]),
    );
    assert!(s.object(bears).unwrap().tapped && s.object(cub).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 10);
}

/// Rules 118.8 / 701.26a: "tap an untapped artifact you control or pay
/// {1}" (Disruption Protocol): an artifact named taps; nothing named (or an
/// empty list) pays the {1}.
#[test]
fn tap_or_pay_taps_the_artifact_named_or_pays_the_mana() {
    let board = |blue: u32| {
        let s = Scenario::new()
            .hand(P0, &[SHOCK, DISRUPTION_PROTOCOL])
            .battlefield(P0, &[ORNITHOPTER])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Blue, blue)
            .build();
        cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
    };
    let s = board(2);
    let shock = spell_at(&s, 0);
    let ornithopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let protocol = |s: &GameState, tapped: Vec<ObjectId>| {
        try_cast(
            s,
            P0,
            &DISRUPTION_PROTOCOL,
            vec![Target::Object(shock)],
            Payment {
                additional: vec![AdditionalCost::Tap(tapped)],
                ..Payment::from_pool()
            },
        )
    };
    assert!(
        protocol(&s, vec![]).is_err(),
        "{{1}}{{U}}{{U}} with two mana"
    );
    let after = protocol(&s, vec![ornithopter]).unwrap();
    assert!(after.object(ornithopter).unwrap().tapped);
    let after = resolve_top(&after);
    assert!(after.stack.is_empty(), "the Shock was countered");
    assert_eq!(after.player(P1).life, 20);

    let s = board(3);
    let s = protocol(&s, vec![]).unwrap();
    assert!(!s.object(ornithopter).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

// ----- Per-target cost changes from a static (601.2f) ---------------------

/// "Target creature gets +1/+1 until end of turn. Target creature gets
/// +1/+1 until end of turn." for {3}: two instances of "target", which may
/// be the same creature (601.2c).
fn double_boost() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-double-boost"), "Double Boost", "{3}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::pump(1, 1, 1)]),
    )
}

/// Rules 601.2c / 601.2f: "spells you cast cost {1} less to cast for each
/// target" and "spells your opponents cast cost {1} more to cast for each
/// target" (Hinata, Dawn-Crowned) count the spell's chosen targets, an
/// object chosen for two instances of "target" once (Hinata's ruling).
#[test]
fn cost_changes_for_each_target_count_each_target_once() {
    let board = |hinata: PlayerId, mana: u32| {
        Scenario::new()
            .card_in_hand(P0, double_boost())
            .battlefield(hinata, &[HINATA_DAWN_CROWNED])
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let boost = |s: &GameState, first: &OracleId, second: &OracleId| {
        let card = s.find_in_hand_named(P0, "Double Boost").unwrap();
        let a = s.find_on_battlefield(P0, first).unwrap();
        let b = s.find_on_battlefield(P0, second).unwrap();
        cast_from(
            s,
            P0,
            card,
            vec![Target::Object(a), Target::Object(b)],
            Payment::from_pool(),
        )
    };
    // Yours: {3} less {2} for two creatures, less {1} for one twice.
    assert!(boost(&board(P0, 1), &GRIZZLY_BEARS, &BEAR_CUB).is_ok());
    assert!(boost(&board(P0, 1), &GRIZZLY_BEARS, &GRIZZLY_BEARS).is_err());
    boost(&board(P0, 2), &GRIZZLY_BEARS, &GRIZZLY_BEARS).unwrap();
    // An opponent's: {3} more {2}, or {1}.
    assert!(boost(&board(P1, 4), &GRIZZLY_BEARS, &BEAR_CUB).is_err());
    assert!(boost(&board(P1, 5), &GRIZZLY_BEARS, &BEAR_CUB).is_ok());
    assert!(boost(&board(P1, 4), &GRIZZLY_BEARS, &GRIZZLY_BEARS).is_ok());
}

/// Rules 118.12 / 118.3 / 701.21a: "you may pay {1} and sacrifice an
/// artifact. If you do, ...": both parts are paid together or not at all;
/// the artifact is named in the payment; with no artifact it can't be paid
/// and nothing is asked.
#[test]
fn a_resolution_cost_of_mana_and_a_sacrifice() {
    let smelter = || {
        CardDefinition::enchantment(OracleId::new("test-smelter"), "Test Smelter", "{0}")
            .with_ability(Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAndSacrifice {
                        mana: ManaCost::parse("{1}").unwrap(),
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    },
                    then: Some(Box::new(Effect::gain_life(3))),
                    otherwise: None,
                },
            ))
    };
    let s = Scenario::new()
        .permanent(P0, smelter())
        .battlefield(P0, &[ORNITHOPTER, MOUNTAIN])
        .battlefield(P1, &[SOL_RING])
        .build();
    let source = s.find_on_battlefield_named(P0, "Test Smelter").unwrap();
    let thopter = s.find_on_battlefield(P0, &ORNITHOPTER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let sol_ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::PayCost { sacrifice, .. },
        ..
    }) = &s.pending
    else {
        panic!("expected a pay-cost decision, got {:?}", s.pending);
    };
    assert_eq!(sacrifice, &vec![thopter], "only an artifact you control");
    let with = |sacrificed: Vec<ObjectId>| Payment {
        additional: sacrificed
            .into_iter()
            .map(AdditionalCost::Sacrifice)
            .collect(),
        ..Payment::tap(&[mountain])
    };
    let try_pay = |payment| {
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(payment),
            },
            &ApplyFlags::NONE,
        )
    };
    assert!(
        try_pay(with(vec![])).is_err(),
        "the sacrifice is part of it"
    );
    assert!(try_pay(with(vec![sol_ring])).is_err(), "not their artifact");
    let paid = pay(&s, P0, Some(with(vec![thopter])));
    assert_eq!(paid.player(P0).life, 23);
    assert!(paid.find_in_graveyard(P0, &ORNITHOPTER).is_some());
    assert!(paid.object(mountain).unwrap().tapped);
    // Declined: nothing is paid.
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 20);
    assert!(declined.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    // No artifact: nothing to ask.
    let s = Scenario::new()
        .permanent(P0, smelter())
        .battlefield(P0, &[MOUNTAIN])
        .build();
    let source = s.find_on_battlefield_named(P0, "Test Smelter").unwrap();
    let s = resolve_top(&activate(&s, P0, source, 0, vec![], Payment::default()).unwrap());
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

/// Rules 602.2b / 118.3: "Return two lands you control to their owner's
/// hand: ..." needs exactly two different such permanents named; both are
/// returned.
#[test]
fn returning_several_permanents_as_a_cost() {
    let altar = CardDefinition::artifact(OracleId::new("test-return-two"), "Return Two", "{0}")
        .with_ability(
            Ability::activated(
                vec![Cost::return_permanents(
                    ObjectFilter::permanent().with_type(CardType::Land),
                    2,
                )],
                vec![],
                Effect::gain_life(5),
            )
            .with_text("Return two lands you control to their owner's hand: You gain 5 life."),
        );
    let s = Scenario::new()
        .permanent(P0, altar)
        .battlefield(P0, &[FOREST, ISLAND])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Return Two").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Return(*id)).collect(),
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, altar, 0, vec![], pay(&[forest])).is_err(),
        "one"
    );
    assert!(
        activate(&s, P0, altar, 0, vec![], pay(&[forest, forest])).is_err(),
        "the same twice"
    );
    let s = resolve_top(&activate(&s, P0, altar, 0, vec![], pay(&[forest, island])).unwrap());
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &ISLAND).is_some());
}

/// Rules 107.1c / 107.3 / 118.12: "you may pay any amount of {R}": the
/// payer chooses how much, paid only with red mana (the mana named from
/// the pool, or all the red mana there); other mana stays; "that much" is
/// the amount paid.
/// Rules 118.12 / 603.12a: "you may pay {1}{W} any number of times. When
/// you pay this cost one or more times, ... that many": the payer names
/// how many times (`Payment::times`), pays the cost that many times, and
/// the reflexive trigger triggers once with that number (none for zero).
#[test]
fn paying_a_cost_any_number_of_times() {
    let surge = CardDefinition::sorcery(OracleId::new("test-surge-times"), "Test Surge", "{0}")
        .spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAnyNumberOfTimes(ManaCost::parse("{1}{W}").unwrap()),
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    }),
                })),
                otherwise: None,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, surge)
        .mana(P0, ManaType::White, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Surge").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(
        queries::pending_description(&s)
            .unwrap()
            .text
            .contains("any number of times")
    );
    // Twice: {2}{W}{W}, then the reflexive trigger gains 2.
    let twice = pay(&s, P0, Some(Payment::from_pool().times(2)));
    assert_eq!(twice.player(P0).mana_pool.total(), 1);
    let twice = resolve_top(&twice);
    assert_eq!(twice.player(P0).life, 22);
    // Three times is more than the pool.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool().times(3)),
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Declined: nothing triggers.
    let none = pay(&s, P0, None);
    assert!(none.stack.is_empty());
    assert_eq!(none.player(P0).life, 20);
}

#[test]
fn paying_any_amount_of_one_color() {
    let fire = CardDefinition::sorcery(OracleId::new("test-fire"), "Test Fire", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::AnyAmountOf(Color::Red),
            then: Some(Box::new(Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::X,
            })),
            otherwise: None,
        },
    );
    let asked = |with: Scenario| {
        let s = with
            .card_in_hand(P0, fire.clone())
            .mana(P0, ManaType::Red, 3)
            .mana(P0, ManaType::Green, 2)
            .build();
        let card = s.find_in_hand_named(P0, "Test Fire").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap())
    };
    let s = asked(Scenario::new());
    assert!(
        queries::pending_description(&s)
            .unwrap()
            .text
            .contains("{R}")
    );
    // All the red mana: 3.
    let all = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(all.player(P1).life, 17);
    assert_eq!(all.player(P0).mana_pool.get(ManaType::Red), 0);
    assert_eq!(all.player(P0).mana_pool.get(ManaType::Green), 2);
    // Two named red units.
    let reds: Vec<usize> = s
        .player(P0)
        .mana_pool
        .units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.kind == ManaType::Red)
        .map(|(i, _)| i)
        .take(2)
        .collect();
    let two = pay(&s, P0, Some(Payment::from_pool().with_pool(reds)));
    assert_eq!(two.player(P1).life, 18);
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Red), 1);
    // Green can't pay it.
    let green: Vec<usize> = s
        .player(P0)
        .mana_pool
        .units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.kind == ManaType::Green)
        .map(|(i, _)| i)
        .collect();
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool().with_pool(green)),
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Unless it's spent as though it were red (609.4b).
    let lens = CardDefinition::artifact(OracleId::new("test-lens"), "Lens", "{0}").with_ability(
        Ability::Static(StaticAbility::spend_mana_as_though(
            Some(Color::Green),
            Some(Color::Red),
        )),
    );
    let s = asked(Scenario::new().permanent(P0, lens));
    let all = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(all.player(P1).life, 15);
}

// ----- A cost of several parts paid together (118.12) ------------------------------------

/// "You may pay {1} and discard a card. If you do, draw a card."
fn test_theory() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-theory"), "Test Theory", "{0}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::All(vec![
                ResolutionCost::Mana {
                    mana: ManaCost::parse("{1}").unwrap(),
                    life: 0,
                },
                ResolutionCost::Discard { count: 1 },
            ]),
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        },
    )
}

fn theory(hand: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, test_theory())
        .hand(P0, hand)
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Theory").unwrap();
    resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
}

/// Rule 118.12: both parts are paid together: the mana and the card
/// named in the payment; then the draw.
#[test]
fn a_cost_of_mana_and_a_discard_is_paid_together() {
    let s = theory(&[FOREST]);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        }),
    );
    assert!(paid.find_in_graveyard(P0, &FOREST).is_some());
    assert!(paid.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    // Not naming the card to discard doesn't pay the cost.
    assert!(
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment::from_pool())
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Declining pays nothing and draws nothing.
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_hand(P0, &FOREST).is_some());
    assert!(declined.find_in_hand(P0, &ISLAND).is_none());
    assert_eq!(declined.player(P0).mana_pool.total(), 1);
}

/// Rule 118.3: with no card to discard, the whole cost can't be paid.
#[test]
fn a_cost_with_a_part_that_cant_be_paid_cant_be_paid() {
    let s = theory(&[]);
    assert!(s.pending.is_none(), "nothing to decide");
    assert!(s.find_in_hand(P0, &ISLAND).is_none());
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

/// "You may sacrifice two creatures, pay 3 life, and have target opponent
/// draw three cards. If you don't, you lose 1 life."
fn test_bargain() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-bargain"), "Test Bargain", "{0}").spell(
        vec![TargetSpec::opponent()],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::All(vec![
                ResolutionCost::SacrificeSeveral {
                    filter: ObjectFilter::creature().you_control(),
                    count: 2,
                },
                ResolutionCost::Mana {
                    mana: ManaCost::parse("{0}").unwrap(),
                    life: 3,
                },
                ResolutionCost::Perform {
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    }),
                    payable: None,
                },
            ]),
            then: None,
            otherwise: Some(Box::new(Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            })),
        },
    )
}

fn bargain(creatures: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .card_in_hand(P0, test_bargain())
        .battlefield(P0, creatures)
        .unknown_library(P1, 5)
        .build();
    let card = s.find_in_hand_named(P0, "Test Bargain").unwrap();
    let target = vec![Target::Player(P1)];
    resolve_top(&cast_from(&s, P0, card, target, Payment::from_pool()).unwrap())
}

/// Rules 118.12 / 701.21a / 118.1: several permanents, life and an action,
/// all of it or none.
#[test]
fn a_cost_sacrifices_several_and_has_an_opponent_draw() {
    let s = bargain(&[BEAR_CUB, BEAR_CUB, BEAR_CUB]);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let paying = |ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::PayCost {
                player: P0,
                payment: Some(Payment {
                    additional: ids.iter().copied().map(AdditionalCost::Sacrifice).collect(),
                    ..Payment::from_pool()
                }),
            },
            &ApplyFlags::NONE,
        )
    };
    let words = queries::pending_description(&s).unwrap().text;
    assert!(words.contains("sacrifice 2 creatures"), "{words}");
    assert!(words.contains("draws 3 cards"), "{words}");
    assert!(paying(&bears[..1]).is_err(), "one isn't two");
    assert!(paying(&[bears[0], bears[0]]).is_err(), "nor twice the same");
    let paid = paying(&bears[..2]).unwrap();
    assert_eq!(paid.find_all_on_battlefield(P0, &BEAR_CUB).len(), 1);
    assert_eq!(paid.player(P0).life, 17);
    assert_eq!(paid.player(P1).hand.len(), 3);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 19);
    assert_eq!(declined.player(P1).hand.len(), 0);
}

/// Rule 118.3: with one creature, two can't be sacrificed.
#[test]
fn a_cost_of_two_sacrifices_cant_be_paid_with_one() {
    let s = bargain(&[BEAR_CUB]);
    assert!(s.pending.is_none(), "nothing to decide");
    assert_eq!(s.player(P0).life, 19);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

// ----- "The next spell costs {X} less", X fixed as it resolves (608.2h, 601.2f) ----------

/// "{0}: The next instant or sorcery spell you cast this turn costs {X}
/// less to cast, where X is this creature's power as this ability
/// resolves."
fn test_muse() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-muse"),
        "Test Muse",
        "{0}",
        &["Djinn"],
        2,
        4,
    )
    .with_ability(Ability::activated(
        vec![],
        vec![],
        Effect::NextSpellThisTurn {
            spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ability: Box::new(Ability::CostsLessBy(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            })),
        },
    ))
}

fn test_bigger_bolt() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-big-bolt"), "Test Big Bolt", "{4}")
        .spell(vec![TargetSpec::player()], Effect::damage(3, 0))
}

/// Rules 608.2h / 601.2f: X is the power as the ability resolves (2), not
/// later (4); the reduction applies to the next instant or sorcery only.
#[test]
fn a_next_spell_cost_reduction_is_fixed_as_it_resolves() {
    let base = Scenario::new()
        .permanent(P0, test_muse())
        .card_in_hand(P0, test_bigger_bolt())
        .card_in_hand(P0, test_bigger_bolt())
        .build();
    let muse = base
        .permanents()
        .find(|o| o.card.name == "Test Muse")
        .unwrap()
        .id;
    let s = resolve_top(&activate(&base, P0, muse, 0, vec![], Payment::from_pool()).unwrap());
    let mut grown = s.clone();
    grown
        .object_mut(muse)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 2);
    assert_eq!(grown.power(muse), Some(4));
    let bolts: Vec<ObjectId> = grown
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| grown.object(*id).unwrap().card.name == "Test Big Bolt")
        .collect();
    let with_mana = |n: u32| {
        Scenario::new()
            .mana(P0, ManaType::Colorless, n)
            .add_to(&grown)
    };
    let cast_bolt = |s: &GameState, bolt: ObjectId| {
        apply(
            s,
            GameAction::cast(P0, bolt)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_bolt(&with_mana(1), bolts[0]).is_err(),
        "{{4}} less 2, not 4"
    );
    let s = cast_bolt(&with_mana(2), bolts[0]).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    let s = resolve_top(&s);
    let s = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    assert!(cast_bolt(&s, bolts[1]).is_err(), "only the next spell");
}

/// Rules 601.2b / 601.2f / 702.33d: "the first kicked spell you cast each
/// turn costs {1} less to cast": the kicker announced counts as the total
/// cost is determined; an unkicked spell and the second kicked one pay in
/// full.
#[test]
fn a_reduction_for_kicked_spells_sees_the_announced_kicker() {
    let gecko = CardDefinition::enchantment(OracleId::new("test-gecko"), "Test Gecko", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .kicked()
                .nth_among_spells_this_turn(1, ObjectFilter::spell().kicked()),
            amount: 1,
            per: None,
        }));
    let kicker_spell = || {
        CardDefinition::sorcery(OracleId::new("test-kick"), "Test Kick", "{1}")
            .with_ability(Ability::Kicker(ManaCost::parse("{1}").unwrap()))
            .spell(vec![], Effect::gain_life(1))
    };
    let s = Scenario::new()
        .permanent(P0, gecko)
        .card_in_hand(P0, kicker_spell())
        .card_in_hand(P0, kicker_spell())
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let cards = s.player(P0).hand.clone();
    let cast_kicked = |s: &GameState, card: ObjectId| {
        cast_from(
            s,
            P0,
            card,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Kicker { times: 1 }],
                ..Payment::from_pool()
            },
        )
    };
    // Unkicked, no reduction: {1} with no mana can't be paid.
    let broke = Scenario::new().add_to(&s);
    let broke = {
        let mut b = broke;
        b.player_mut(P0).mana_pool.clear();
        b
    };
    assert!(cast_from(&broke, P0, cards[0], vec![], Payment::from_pool()).is_err());
    // {1} + kicker {1}, less {1}: one mana is enough.
    let s = resolve_top(&cast_kicked(&s, cards[0]).unwrap());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    // The second kicked spell this turn pays {2}.
    let s1 = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s);
    assert!(cast_kicked(&s1, cards[1]).is_err());
    let s2 = Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(&s);
    assert!(cast_kicked(&s2, cards[1]).is_ok());
}

/// Rules 601.2c / 601.2f: "spells you cast that target a creature cost {2}
/// less": the targets are chosen before the total cost is determined.
#[test]
fn a_static_reduction_for_spells_that_target_sees_the_chosen_targets() {
    let duelist = CardDefinition::enchantment(OracleId::new("test-duelist"), "Test Duelist", "{0}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().targeting(ObjectFilter::creature()),
            amount: 2,
            per: None,
        }));
    let zap = CardDefinition::instant(OracleId::new("test-zap"), "Test Zap", "{2}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0));
    let s = Scenario::new()
        .permanent(P0, duelist)
        .card_in_hand(P0, zap)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Zap").unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).is_err(),
        "a player: {{2}}"
    );
    // A spell with no target pays in full.
    let plain = CardDefinition::sorcery(OracleId::new("test-plain"), "Test Plain", "{2}")
        .spell(vec![], Effect::gain_life(1));
    let t = Scenario::new().card_in_hand(P0, plain).add_to(&s);
    let plain = t.find_in_hand_named(P0, "Test Plain").unwrap();
    assert!(cast_from(&t, P0, plain, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().damage, 1);
}

/// Rules 601.2f / 113.1b / 611.2a: a cost reduction a resolved effect gave
/// a player ("creature spells you cast cost {1} less this turn") applies to
/// the spells that player casts, as one from a permanent would.
#[test]
fn a_cost_reduction_given_to_a_player_applies() {
    let gift = CardDefinition::sorcery(OracleId::new("test-gift"), "Gift", "{0}").spell(
        vec![],
        Effect::player_gets(
            PlayerRef::Controller,
            StaticAbility::CostReduction {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
                amount: 1,
                per: None,
            },
        ),
    );
    let s = Scenario::new()
        .card_in_hand(P0, gift)
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
    let gift = s.find_in_hand(P0, &OracleId::new("test-gift")).unwrap();
    let s = resolve_top(&cast_from(&s, P0, gift, vec![], Payment::from_pool()).unwrap());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Rules 107.3a / 601.2b / 701.9a: a spell whose only X is in its
/// additional cost "discard X cards" announces X as it's cast, and
/// discards exactly X other cards.
#[test]
fn a_spell_with_discard_x_as_an_additional_cost() {
    let study = CardDefinition::sorcery(OracleId::new("test-study"), "Study", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, study)
        .hand(P0, &[ISLAND, FOREST, MOUNTAIN])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .build();
    let card = s.find_in_hand_named(P0, "Study").unwrap();
    let discards: Vec<ObjectId> = [ISLAND, FOREST]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let cast_x = |x: u32, ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
                    ..Payment::default()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(2, &discards[..1]).is_err(), "exactly X cards");
    let s = resolve_top(&cast_x(2, &discards).unwrap());
    assert_eq!(
        s.player(P0).graveyard.len(),
        3,
        "two discarded and the spell"
    );
    assert_eq!(s.player(P0).hand.len(), 3, "the Mountain and two drawn");
}

/// Rules 107.3a / 601.2b / 702.34a (Conflagrate: "Flashback—{R}{R},
/// Discard X cards"): cast with flashback, the mana cost's X isn't paid,
/// but the rest of the flashback cost names X, so X is still announced and
/// exactly X cards are discarded; the spell's X is that value.
#[test]
fn rule_702_34a_x_announced_for_a_flashback_costs_discard_x() {
    let flare = CardDefinition::sorcery(OracleId::new("test-flare"), "Flare", "{X}{X}{R}")
        .with_ability(Ability::flashback("{R}{R}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_graveyard(P0, flare)
        .hand(P0, &[ISLAND, FOREST, PLAINS])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard_named(P0, "Flare").unwrap();
    let discards: Vec<ObjectId> = [ISLAND, FOREST]
        .iter()
        .map(|c| s.find_in_hand(P0, c).unwrap())
        .collect();
    let cast_x = |x: u32, ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .payment(Payment {
                    alternative: Some(AlternativeCost::Flashback),
                    additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
                    ..Payment::from_pool()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(2, &discards[..1]).is_err(), "exactly X cards");
    let s = resolve_top(&cast_x(2, &discards).unwrap());
    assert_eq!(s.player(P1).life, 18, "X is 2");
    assert_eq!(s.player(P0).hand.len(), 1, "two discarded");
    assert!(
        s.find_in_graveyard_named(P0, "Flare").is_none(),
        "exiled after flashback"
    );
}

/// Rules 118.3 / 401.4 / 602.2b (Timestream Navigator): "put this creature
/// on the bottom of its owner's library" as a cost: paid as the ability is
/// activated (it's gone before the ability resolves), beneath the cards
/// already there; the ability still resolves.
#[test]
fn rule_118_3_a_cost_putting_this_on_the_bottom_of_its_owners_library() {
    let navigator = CardDefinition::creature(
        OracleId::new("test-navigator"),
        "Test Navigator",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PutThisOnBottomOfLibrary],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{T}, Put this creature on the bottom of its owner's library: You gain 2 life."),
    );
    let s = Scenario::new()
        .permanent(P0, navigator)
        .unknown_library(P0, 3)
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Navigator").unwrap();
    let s = activate(&s, P0, me, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_on_battlefield_named(P0, "Test Navigator").is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Test Navigator");
    assert_eq!(s.player(P0).library.len(), 4);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 202.3e / 601.2f: a spell's mana value counts the X chosen for it
/// while it's being cast, so "spells with mana value 4 or greater cost {X}
/// less" (The Scarlet Witch, power 2) reduces {X}{R}{R} with X = 2, not
/// with X = 1.
#[test]
fn rule_202_3e_a_cost_reduction_by_mana_value_counts_the_x_chosen() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SCARLET_WITCH])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PHOTON_BLAST_BARRAGE])
        .mana(P0, ManaType::Red, 2)
        .build();
    let barrage = s.find_in_hand(P0, &PHOTON_BLAST_BARRAGE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast_with = |x: u32| {
        apply(
            &s,
            GameAction::cast(P0, barrage)
                .targets(vec![Target::Object(cub)])
                .x(x)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(
        cast_with(1).is_err(),
        "mana value 3: no reduction, {{1}}{{R}}{{R}}"
    );
    let cast = cast_with(2).expect("mana value 4: {X} paid by the reduction");
    assert!(cast.player(P0).mana_pool.is_empty());
}

/// Rules 604.3 / 601.2f: a characteristic-defining ability works in every
/// zone, so a spell's power as it's cast is the one it defines: Enigma
/// Drake with four instant and sorcery cards in its caster's graveyard is
/// a creature spell with power 4, which Goreclaw makes cost {2} less.
#[test]
fn rule_604_3_a_cost_reduction_by_power_reads_a_characteristic_defining_power() {
    let drake_with = |cards: usize| {
        Scenario::new()
            .battlefield(P0, &[GORECLAW_TERROR_OF_QAL_SISMA])
            .hand(P0, &[ENIGMA_DRAKE])
            .graveyard(P0, &vec![LIGHTNING_BOLT; cards])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = drake_with(4);
    assert!(try_cast(&s, P0, &ENIGMA_DRAKE, vec![], Payment::from_pool()).is_ok());
    let s = drake_with(3);
    assert!(
        try_cast(&s, P0, &ENIGMA_DRAKE, vec![], Payment::from_pool()).is_err(),
        "power 3: no reduction"
    );
}

/// Rules 701.17a / 701.17b / 118.3: "Mill a card" as a cost puts the top
/// card of the library into the graveyard as the cost is paid, and can't
/// be paid with an empty library.
#[test]
fn rule_701_17b_a_mill_cost_needs_the_cards_to_mill() {
    let concoction =
        CardDefinition::enchantment(OracleId::new("test-concoction"), "Test Concoction", "{B}")
            .with_ability(
                Ability::activated(vec![Cost::Mill(1)], vec![], Effect::gain_life(1))
                    .with_text("Mill a card: You gain 1 life."),
            );
    let s = Scenario::new()
        .permanent(P0, concoction.clone())
        .library(P0, &[FOREST, ISLAND])
        .build();
    let source = s.find_on_battlefield_named(P0, "Test Concoction").unwrap();
    let paid = activate(&s, P0, source, 0, vec![], Payment::from_pool()).unwrap();
    assert!(
        paid.find_in_graveyard(P0, &FOREST).is_some(),
        "the top card milled"
    );
    assert_eq!(paid.player(P0).library.len(), 1);

    let empty = Scenario::new().permanent(P0, concoction).build();
    let source = empty
        .find_on_battlefield_named(P0, "Test Concoction")
        .unwrap();
    assert!(activate(&empty, P0, source, 0, vec![], Payment::from_pool()).is_err());
}

/// Rules 118.12 / 608.2c / 400.7j: "you may pay {1} and discard a card. If
/// you do, you gain life equal to the discarded card's mana value": the
/// card the cost discarded is what the effect that follows names
/// (`Objects::LastMoved`), as it is in the graveyard.
#[test]
fn rule_118_12_the_card_a_resolution_cost_discarded_is_named_after() {
    let insight = CardDefinition::sorcery(OracleId::new("test-insight"), "Test Insight", "{0}")
        .spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::All(vec![
                    ResolutionCost::Mana {
                        mana: ManaCost::parse("{1}").unwrap(),
                        life: 0,
                    },
                    ResolutionCost::Discard { count: 1 },
                ]),
                then: Some(Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Called(Name::PAID),
                        what: Quantity::ManaValue,
                    },
                })),
                otherwise: None,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, insight)
        .hand(P0, &[SIEGE_WURM])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Insight").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let wurm = s.find_in_hand(P0, &SIEGE_WURM).unwrap();
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Discard(wurm)],
            ..Payment::from_pool()
        }),
    );
    assert!(paid.find_in_graveyard(P0, &SIEGE_WURM).is_some());
    assert_eq!(paid.player(P0).life, 27, "the Wurm's mana value, 7");
}

/// Rules 107.3a / 601.2b / 701.21a: "As an additional cost to cast this
/// spell, sacrifice X creatures. Destroy X target creatures": X is
/// announced as it's cast, exactly X creatures you control are sacrificed,
/// and it takes exactly X targets.
#[test]
fn rule_107_3a_a_spell_with_sacrifice_x_as_an_additional_cost() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Purge", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeX(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::creature().exactly(Amount::X)],
            Effect::Destroy(Objects::EachTarget),
        );
    let s = Scenario::new()
        .card_in_hand(P0, purge)
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .battlefield(P1, &[SERRA_ANGEL, LLANOWAR_ELVES])
        .build();
    let card = s.find_in_hand_named(P0, "Purge").unwrap();
    let mine = [
        s.find_on_battlefield(P0, &BEAR_CUB).unwrap(),
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap(),
    ];
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let theirs = [
        s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap(),
        s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap(),
    ];
    let cast_x = |x: u32, sacrificed: &[ObjectId], targets: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(targets.iter().map(|t| Target::Object(*t)).collect())
                .payment(Payment {
                    additional: sacrificed
                        .iter()
                        .map(|id| AdditionalCost::Sacrifice(*id))
                        .collect(),
                    ..Payment::default()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.has_x, "X is announced");
    let choice = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::SacrificeX)
        .expect("the sacrifice is asked for");
    assert_eq!(choice.candidates.len(), 2, "the two creatures");
    assert!(
        cast_x(2, &mine[..1], &theirs).is_err(),
        "exactly X creatures"
    );
    assert!(
        cast_x(2, &[mine[0], forest], &theirs).is_err(),
        "creatures only"
    );
    assert!(cast_x(2, &mine, &theirs[..1]).is_err(), "exactly X targets");
    let cast = cast_x(2, &mine, &theirs).unwrap();
    assert!(
        mine.iter().all(|id| cast.object(*id).is_none()),
        "sacrificed"
    );
    let s = resolve_top(&cast);
    assert!(s.permanents_controlled_by(P1).is_empty());
}

/// Rules 107.3a / 118.3 / 601.2b: "As an additional cost to cast this
/// spell, exile X cards from your graveyard": the query says X cards are
/// asked for, exactly X once X is announced, and only that many pay.
#[test]
fn rule_107_3a_a_spell_with_exile_x_cards_as_an_additional_cost() {
    let cost = Cost::ExileAnyNumber {
        filter: ObjectFilter::card_in_graveyard().you_own(),
        together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
    };
    let scrying = CardDefinition::sorcery(OracleId::new("test-scrying"), "Scrying", "{0}")
        .with_ability(Ability::AdditionalCost(cost.clone()))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, scrying)
        .graveyard(P0, &[FOREST; 3])
        .build();
    let card = s.find_in_hand_named(P0, "Scrying").unwrap();
    let info = queries::cast_info(&s, card, false).unwrap();
    assert!(info.has_x, "X is announced");
    let choice = &info.costs[0];
    assert_eq!(choice.kind, queries::CostChoiceKind::ExileX);
    assert_eq!(choice.candidates.len(), 3);
    // The simplest cast exiles none, though there are cards to exile.
    let simplest = queries::cast_action(&s, card, false, None);
    assert!(
        matches!(simplest, Some(GameAction::CastSpell { x: 0, .. })),
        "{simplest:?}"
    );
    let at_2 = queries::cost_choices_with_x(&s, P0, card, &[cost], Some(2));
    assert_eq!(at_2[0].kind, queries::CostChoiceKind::ExileAny);
    assert_eq!((at_2[0].count, at_2[0].max), (2, Some(2)));
    let cast_x = |x: u32, exiled: usize| {
        let named = choice.candidates[..exiled].iter();
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: named.map(|id| AdditionalCost::Exile(*id)).collect(),
                    ..Payment::default()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(2, 1).is_err() && cast_x(1, 2).is_err());
    let s = resolve_top(&cast_x(2, 2).unwrap());
    assert_eq!((s.player(P0).life, s.exile.len()), (22, 2));
}

/// A {1}{R} instant dealing 2 damage to any target.
fn zap() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-zap"), "Zap", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Fixed(2),
        },
    )
}

/// Rules 601.2f / 118.7a: "Spells your opponents cast that target this
/// creature cost {1} less to cast" reduces the total cost of an opponent's
/// spell once its targets are chosen (601.2c), whoever controls the
/// reducing ability: not its controller's spell, not a spell targeting
/// something else.
#[test]
fn rule_601_2f_spells_targeting_this_cost_less_for_opponents() {
    let witch = CardDefinition::creature(OracleId::new("test-witch"), "Witch", "{3}{B}", &[], 4, 2)
        .with_ability(Ability::Static(StaticAbility::TargetingCostsLess {
            casters: Who::Opponent,
            target: TargetFilter::Object(ObjectFilter::attached_self()),
            amount: 1,
        }));
    let s = Scenario::new()
        .permanent(P0, witch)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, zap())
        .card_in_hand(P1, zap())
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let witch = s.find_on_battlefield_named(P0, "Witch").unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_in_hand_named(P0, "Zap").unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            mine,
            vec![Target::Object(witch)],
            Payment::from_pool()
        )
        .is_err()
    );
    // P1 casts its instant with priority.
    let mut theirs_turn = s.clone();
    theirs_turn.priority = Some(P1);
    let theirs = theirs_turn.find_in_hand_named(P1, "Zap").unwrap();
    assert!(
        cast_from(
            &theirs_turn,
            P1,
            theirs,
            vec![Target::Object(witch)],
            Payment::from_pool()
        )
        .is_ok()
    );
    assert!(
        cast_from(
            &theirs_turn,
            P1,
            theirs,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Rules 601.2f / 118.7a / 613.10: "Instant and sorcery spells cost {2}
/// less to cast", every player's: a cost reduction given to each player
/// (`StaticAbility::ForPlayers`) reduces an opponent's spell as well as
/// the controller's, and only the spells it names.
#[test]
fn rule_601_2f_a_cost_reduction_for_every_players_spells() {
    let melee = CardDefinition::enchantment(OracleId::new("test-melee"), "Melee", "{0}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::CostReduction {
                spells: ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                amount: 2,
                per: None,
            }),
        }));
    let big_zap = CardDefinition::instant(OracleId::new("test-zap3"), "Big Zap", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0));
    let ogre = CardDefinition::creature(
        OracleId::new("test-ogre"),
        "Ogre",
        "{2}{R}",
        &["Ogre"],
        3,
        3,
    );
    for (caster, active) in [(P1, P1), (P0, P0)] {
        let s = Scenario::new()
            .permanent(P0, melee.clone())
            .active_player(active)
            .card_in_hand(caster, big_zap.clone())
            .card_in_hand(caster, ogre.clone())
            .mana(caster, ManaType::Red, 1)
            .build();
        let zap = s.find_in_hand_named(caster, "Big Zap").unwrap();
        let creature = s.find_in_hand_named(caster, "Ogre").unwrap();
        assert!(
            cast_from(
                &s,
                caster,
                zap,
                vec![Target::Player(P0)],
                Payment::from_pool()
            )
            .is_ok(),
            "{caster:?}'s instant costs {{R}}"
        );
        assert!(
            cast_from(&s, caster, creature, vec![], Payment::from_pool()).is_err(),
            "a creature spell costs full price"
        );
    }
}

/// Rules 601.2f / 118.7a / 303.4e: "Spells you cast that target enchanted
/// player cost {1} less to cast", on an Aura attached to a player.
#[test]
fn rule_601_2f_spells_targeting_the_enchanted_player_cost_less() {
    let curse = CardDefinition::aura_enchanting_player(
        OracleId::new("test-curse"),
        "Curse",
        "{1}",
        ControllerFilter::Any,
    )
    .with_ability(Ability::Static(StaticAbility::TargetingCostsLess {
        casters: Who::You,
        target: TargetFilter::Player(ControllerFilter::EnchantedPlayer),
        amount: 1,
    }));
    let mut s = Scenario::new()
        .permanent(P0, curse)
        .card_in_hand(P0, zap())
        .mana(P0, ManaType::Red, 1)
        .build();
    let curse = s.find_on_battlefield_named(P0, "Curse").unwrap();
    s.object_mut(curse).unwrap().attached_to_player = Some(P1);
    let zap = s.find_in_hand_named(P0, "Zap").unwrap();
    assert!(cast_from(&s, P0, zap, vec![Target::Player(P1)], Payment::from_pool()).is_ok());
    assert!(cast_from(&s, P0, zap, vec![Target::Player(P0)], Payment::from_pool()).is_err());
}

/// "{0}, Put a card an opponent owns from exile into that player's
/// graveyard: Draw a card."
fn exile_processor() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-processor"), "Test Processor", "{0}").with_ability(
        Ability::activated(
            vec![Cost::put_into_graveyard(
                ObjectFilter::card_in_exile().owned_by(ControllerFilter::Opponent),
                1,
            )],
            vec![],
            Effect::draw(1),
        ),
    )
}

/// Rules 118.3 / 602.2b: "put a card an opponent owns from exile into that
/// player's graveyard" as a cost: the card named moves to its owner's
/// graveyard; a card its controller owns can't pay it, and with none the
/// ability can't be activated.
#[test]
fn rule_118_3_putting_an_exiled_card_into_its_owners_graveyard_as_a_cost() {
    let s = Scenario::new()
        .permanent(P0, exile_processor())
        .exile(P1, &[GRIZZLY_BEARS])
        .exile(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let me = s.find_on_battlefield_named(P0, "Test Processor").unwrap();
    let owned_by = |p| {
        s.exile
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().owner == p)
            .unwrap()
    };
    let (theirs, mine) = (owned_by(P1), owned_by(P0));
    // The query offers only the opponent's card.
    let info = &mtg_engine::queries::abilities(&s, me, None)[0];
    assert_eq!(
        info.costs[0].kind,
        mtg_engine::queries::CostChoiceKind::PutIntoGraveyard
    );
    assert_eq!(info.costs[0].candidates, vec![theirs]);
    let pay = |id| Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(id)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, me, 0, vec![], pay(mine)).is_err());
    assert!(activate(&s, P0, me, 0, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], pay(theirs)).unwrap());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    // With nothing an opponent owns in exile, it can't be paid.
    let info = &mtg_engine::queries::abilities(&s, me, None)[0];
    assert!(info.costs[0].candidates.is_empty());
}

/// Rules 118.12 / 118.3: "You may put two cards an opponent owns from exile
/// into that player's graveyard. If you do, you gain 5 life": with only
/// one such card nothing is asked and nothing happens; with two, both go
/// and the life is gained.
#[test]
fn rule_118_12_you_may_put_exiled_cards_into_a_graveyard_if_you_do() {
    let spell = || {
        CardDefinition::sorcery(OracleId::new("test-process"), "Test Process", "{0}").spell(
            vec![],
            Effect::if_you_put_into_graveyard(
                ObjectFilter::card_in_exile().owned_by(ControllerFilter::Opponent),
                2,
                Effect::gain_life(5),
            ),
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, spell())
        .exile(P1, &[GRIZZLY_BEARS])
        .exile(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Process").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.player(P0).life, 20);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());

    let s = Scenario::new()
        .card_in_hand(P0, spell())
        .exile(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Test Process").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let named = |s: &GameState, n: &str| {
        s.exile
            .iter()
            .copied()
            .find(|id| s.object(*id).unwrap().card.name == n)
            .unwrap()
    };
    let picked = vec![named(&s, "Grizzly Bears"), named(&s, "Savannah Lions")];
    let s = choose(&s, P0, picked);
    assert!(s.exile.len() == 1, "the third stays");
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
}

/// Rules 118.7b-c and the exception a card states: "cost {B}{R} less to
/// cast. This effect reduces only the amount of colored mana you pay": {2}{R}
/// costs {2} ({B} reduces nothing, not {1}), {B}{R} costs nothing.
#[test]
fn rule_118_7c_a_reduction_of_colored_mana_only() {
    let monger = CardDefinition::creature(
        OracleId::new("test-monger"),
        "Test Monger",
        "{3}",
        &[],
        2,
        3,
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{B}{R}")
            .reducing_only_colored_mana(),
    ));
    let s = Scenario::new()
        .permanent(P0, monger)
        .card_in_hand(P0, instant_costing("red", "{2}{R}"))
        .card_in_hand(P0, instant_costing("both", "{B}{R}"))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let red = s.find_in_hand_named(P0, "red").unwrap();
    assert!(
        cast_from(&s, P0, red, vec![], Payment::from_pool()).is_err(),
        "{{2}}{{R}} still costs {{2}}"
    );
    let both = s.find_in_hand_named(P0, "both").unwrap();
    let after = cast_from(&s, P0, both, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 1, "free");
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::creature(
                OracleId::new("test-monger"),
                "Test Monger",
                "{3}",
                &[],
                2,
                3,
            )
            .with_ability(Ability::Static(
                StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{B}{R}")
                    .reducing_only_colored_mana(),
            )),
        )
        .card_in_hand(P0, instant_costing("red", "{2}{R}"))
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let red = s.find_in_hand_named(P0, "red").unwrap();
    let after = cast_from(&s, P0, red, vec![], Payment::from_pool()).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 0, "it cost {{2}}");
}

/// "Discard two nonland cards with the same name: Draw four cards."
fn test_chimes() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-chimes"),
        "Test Chimes",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::discard_cards(
                ObjectFilter::card_in_hand().not_type(CardType::Land),
                2,
                vec![Together::Share(SharedQuality::Name)],
            )],
            vec![],
            Effect::draw(4),
        )
        .with_text("Discard two nonland cards with the same name: Draw four cards."),
    )
}

fn discards(cards: &[ObjectId]) -> Payment {
    Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::default()
    }
}

/// Rules 118.3 / 701.9a / 201.2: "discard two nonland cards with the same
/// name": exactly two different cards from hand, both matching, sharing a
/// name; anything else can't pay it.
#[test]
fn rule_118_3_discard_two_cards_with_the_same_name() {
    let s = Scenario::new()
        .permanent(P0, test_chimes())
        .hand(
            P0,
            &[GRIZZLY_BEARS, GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST, FOREST],
        )
        .library(P0, &[ISLAND; 5])
        .build();
    let chimes = s.find_on_battlefield_named(P0, "Test Chimes").unwrap();
    let hand = s.player(P0).hand.clone();
    let by = |c: &OracleId| -> Vec<ObjectId> {
        hand.iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(c))
            .collect()
    };
    let (bears, elves, forests) = (by(&GRIZZLY_BEARS), by(&LLANOWAR_ELVES), by(&FOREST));
    let try_pay = |cards: &[ObjectId]| activate(&s, P0, chimes, 0, vec![], discards(cards));
    assert!(try_pay(&[bears[0], elves[0]]).is_err(), "different names");
    assert!(try_pay(&[forests[0], forests[1]]).is_err(), "lands");
    assert!(try_pay(&[bears[0]]).is_err(), "only one");
    assert!(
        try_pay(&[bears[0], bears[0]]).is_err(),
        "the same card twice"
    );
    let s = resolve_top(&try_pay(&[bears[0], bears[1]]).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).hand.len(), 3 + 4);
}

/// Rules 118.3 / 602.2b: a cost says which of its candidates can't be named
/// together, and leaves out those nothing goes with: beside a card, those
/// with another name; beside a Swamp, the other Swamps, when the cost is "a
/// Swamp and a Forest", which is how it reads.
#[test]
fn rule_118_3_what_cant_be_named_together_for_a_cost() {
    let s = Scenario::new()
        .hand(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
            ],
        )
        .permanent(P0, test_chimes())
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .build();
    let chimes = s.find_on_battlefield_named(P0, "Test Chimes").unwrap();
    let hand = s.player(P0).hand.clone();
    let of = |ids: &[ObjectId], c: &OracleId| -> Vec<ObjectId> {
        let named = |id: &ObjectId| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(c);
        ids.iter().copied().filter(named).collect()
    };
    let (bears, lions) = (of(&hand, &GRIZZLY_BEARS), of(&hand, &SAVANNAH_LIONS));
    let same_name = queries::abilities(&s, chimes, None)[0].costs[0].clone();
    assert_eq!(
        same_name.candidates,
        [bears.clone(), lions.clone()].concat(),
        "there's no other Llanowar Elves"
    );
    assert_eq!(same_name.not_beside[&bears[0]], lions);
    assert_eq!(same_name.not_beside[&lions[1]], bears);

    let land = |t: &str| ObjectFilter::permanent().subtype(t).you_control();
    let cost = Cost::sacrifice_permanents(
        ObjectFilter::permanent()
            .you_control()
            .any_of(vec![land("Swamp"), land("Forest")]),
        2,
        vec![Together::EachMatchesADifferent(vec![
            land("Swamp"),
            land("Forest"),
        ])],
    );
    let choice = queries::cost_choices(&s, P0, chimes, &[cost]).remove(0);
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    assert_eq!(choice.prompt, "Sacrifice a Swamp and a Forest");
    assert_eq!(choice.candidates.len(), 3);
    assert_eq!(choice.not_beside[&swamps[0]], [swamps[1]]);
    assert_eq!(choice.not_beside.len(), 2, "the Forest goes with either");
}

/// "Test Brink" enchantment: "Exile a creature card from your graveyard and
/// pay its mana cost: Create a token that's a copy of that card."
fn brink() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-brink"), "Test Brink", "{0}").with_ability(
        Ability::activated(
            vec![Cost::ExilePayingItsManaCost(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::ExiledForCost,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_text("Exile a creature card: copy it."),
    )
}

/// Rules 602.2b / 601.2f / 118.3: "exile a creature card from your
/// graveyard and pay its mana cost" as an activation cost: the card named
/// in the payment is exiled, and its mana cost is part of the ability's
/// total cost (none paid, the activation is refused); the exiled card is
/// "that card".
#[test]
fn rule_602_2b_exile_a_card_and_pay_its_mana_cost() {
    let s = Scenario::new()
        .permanent(P0, brink())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let src = s.find_on_battlefield_named(P0, "Test Brink").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::default()
    };
    // {1}{G} with only {G}: refused.
    assert!(activate(&s, P0, src, 0, vec![], pay.clone()).is_err());
    let s = Scenario::new()
        .permanent(P0, brink())
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let src = s.find_on_battlefield_named(P0, "Test Brink").unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Exile(bears)],
        ..Payment::default()
    };
    // No card named: refused.
    assert!(activate(&s, P0, src, 0, vec![], Payment::default()).is_err());
    let s = activate(&s, P0, src, 0, vec![], pay).unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "{{1}}{{G}} paid");
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    let s = resolve_top(&s);
    let token = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
}

fn top_spell(s: &GameState) -> ObjectId {
    match s.stack.last().unwrap().source {
        stack::StackSource::Spell(id) => id,
        _ => panic!("a spell on top"),
    }
}

/// Rules 118.3 / 601.2h / 602.2b: "exile an instant or sorcery spell you
/// control" as a cost: a spell on the stack, which leaves it without
/// resolving; not a card in another zone, nor an opponent's spell.
#[test]
fn exiling_a_spell_you_control_as_a_cost() {
    let siphon = with_costs(
        "Siphon",
        vec![Cost::ExileMatching(
            ObjectFilter::spell()
                .any_type(&[CardType::Instant, CardType::Sorcery])
                .you_control(),
        )],
        Effect::gain_life(2),
    );
    let s = Scenario::new()
        .permanent(P0, siphon)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .graveyard(P0, &[GIANT_GROWTH])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield_named(P0, "Siphon").unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let in_graveyard = s.player(P0).graveyard[0];
    let exile = |id: ObjectId| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, id, 0, vec![], exile(in_graveyard)).is_err(),
        "a card in the graveyard isn't a spell"
    );
    let cast = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let spell = top_spell(&cast);
    // The client is offered it as the cost's candidate.
    let info = &queries::abilities(&cast, id, None)[0];
    assert!(info.costs[0].candidates.contains(&spell));
    let s = activate(&cast, P0, id, 0, vec![], exile(spell)).unwrap();
    assert_eq!(s.stack.len(), 1, "the spell left the stack");
    assert_eq!(s.exile.len(), 1);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 22);
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_some(),
        "Shock never resolved"
    );
    // An opponent's spell isn't one you control.
    let theirs = act(&cast, GameAction::pass(P0));
    let theirs = try_cast(
        &theirs,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
    .unwrap();
    let their_spell = top_spell(&theirs);
    let mine = act(&theirs, GameAction::pass(P1));
    assert!(activate(&mine, P0, id, 0, vec![], exile(their_spell)).is_err());
    assert!(activate(&mine, P0, id, 0, vec![], exile(spell)).is_ok());
}

/// Rules 118.3 / 602.2b: "tap any number of untapped creatures you control
/// other than this creature with total power 10 or greater" (Mossbridge
/// Troll): the tapped creatures' powers as the cost is paid must add up to
/// 10; the Troll itself can't help. The client sees each candidate's power.
#[test]
fn tapping_creatures_with_total_power_as_a_cost() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOSSBRIDGE_TROLL,
                MOSSBRIDGE_TROLL,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
            ],
        )
        .build();
    let trolls = s.find_all_on_battlefield(P0, &MOSSBRIDGE_TROLL);
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    let info = &queries::abilities(&s, trolls[0], None)[1];
    let choice = &info.costs[0];
    assert_eq!(choice.power, Some(10));
    assert!(!choice.candidates.contains(&trolls[0]), "other than this");
    assert_eq!(choice.candidates.len(), 4);
    // 5 + 2 + 2: short of 10.
    let short = vec![trolls[1], bears[0], bears[1]];
    assert!(activate(&s, P0, trolls[0], 1, vec![], tap(short)).is_err());
    let with_self = vec![trolls[0], trolls[1], bears[0]];
    assert!(activate(&s, P0, trolls[0], 1, vec![], tap(with_self)).is_err());
    // 5 + 2 + 2 + 2 = 11.
    let enough = vec![trolls[1], bears[0], bears[1], bears[2]];
    let s = activate(&s, P0, trolls[0], 1, vec![], tap(enough.clone())).unwrap();
    assert!(enough.iter().all(|id| s.object(*id).unwrap().tapped));
    let s = resolve_top(&s);
    assert_eq!(s.power(trolls[0]), Some(25));
}

/// Rules 118.3 / 701.20a / 105.2c: "reveal two cards from your hand that
/// share a color" (Illuminated Folio): two different cards with a color in
/// common (colorless cards share none); they stay in hand.
#[test]
fn rule_701_20a_revealing_cards_that_share_a_color_as_a_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[ILLUMINATED_FOLIO])
        .hand(
            P0,
            &[LIGHTNING_BOLT, LIGHTNING_BOLT, BEAR_CUB, ISLAND, ISLAND],
        )
        .library(P0, &[ISLAND; 3])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let folio = s.find_on_battlefield(P0, &ILLUMINATED_FOLIO).unwrap();
    let hand = s.player(P0).hand.clone();
    let reveal = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Reveal(*id)).collect(),
        ..Payment::from_pool()
    };
    let choice = &queries::abilities(&s, folio, None)[0].costs[0];
    assert_eq!(choice.count, 2);
    assert_eq!(choice.candidates, hand[..2], "nothing goes with the others");
    // Red and green; two colorless lands; one card twice; one card.
    for ids in [
        vec![hand[0], hand[2]],
        vec![hand[3], hand[4]],
        vec![hand[0], hand[0]],
        vec![hand[0]],
    ] {
        assert!(activate(&s, P0, folio, 0, vec![], reveal(&ids)).is_err());
    }
    let s = activate(&s, P0, folio, 0, vec![], reveal(&[hand[0], hand[1]])).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 6);
    assert!(s.player(P0).hand.contains(&hand[0]));
}

/// Rules 601.2f / 118.7a / 611.3a: "spells you cast cost {1} less to cast
/// for each card with the same name as that spell in your graveyard": the
/// count is made for the spell being cast (`Predicate::Affected`), and
/// reduces only generic mana.
#[test]
fn rule_601_2f_reduction_counted_for_the_spell_being_cast() {
    let locket = CardDefinition::artifact(OracleId::new("test-locket"), "Locket", "{1}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell(),
            amount: 1,
            per: Some(ObjectFilter::card_in_graveyard().you_own().shares(
                SharedQuality::Name,
                ObjectFilter::in_zone(FilterZone::Any).affected(),
            )),
        }));
    let position = |red: u32, green: u32| {
        Scenario::new()
            .permanent(P0, locket.clone())
            .hand(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .graveyard(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, HILL_GIANT])
            .mana(P0, ManaType::Red, red)
            .mana(P0, ManaType::Green, green)
            .build()
    };
    // Grizzly Bears {1}{G}, two in the graveyard: {G}.
    let s = position(0, 1);
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    // Hill Giant {3}{R}, one in the graveyard: {2}{R}, not {1}{R}.
    let s = position(2, 0);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_err());
    let s = position(3, 0);
    assert!(try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok());
}

/// A test creature with one activated ability: `costs`: `effect`.
fn cost_tester(name: &str, costs: Vec<Cost>, effect: Effect) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{1}",
        &["Soldier"],
        1,
        1,
    )
    .with_ability(Ability::activated(costs, vec![], effect).with_text("cost test"))
}

/// Rules 107.3a / 701.20a / 602.2b: "{1}, Reveal X white cards from your
/// hand, Sacrifice this creature: You gain three times X life" (the
/// Martyrs): X is announced, exactly X matching cards are revealed (they
/// stay in hand), and X reads the announced value as it resolves.
#[test]
fn rule_107_3a_reveal_x_cards_as_a_cost() {
    let martyr = cost_tester(
        "Martyr",
        vec![
            Cost::reveal_x_cards(
                ObjectFilter::card_in_hand().color(mtg_engine::mana::Color::White),
            ),
            Cost::SacrificeThis,
        ],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Scaled(Box::new(Amount::X), 3),
        },
    );
    let s = Scenario::new()
        .permanent(P0, martyr)
        .hand(P0, &[SAVANNAH_LIONS, SAVANNAH_LIONS, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield_named(P0, "Martyr").unwrap();
    let hand = s.player(P0).hand.clone();
    let named = |s: &GameState, n: &str| -> Vec<ObjectId> {
        hand.iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == n)
            .collect()
    };
    let lions = named(&s, "Savannah Lions");
    let bears = named(&s, "Grizzly Bears");
    let reveal = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Reveal(*id)).collect(),
        ..Payment::default()
    };
    // The query asks for X cards once X is known, and for none with X 0.
    let costs = |x| {
        mtg_engine::queries::cost_choices_with_x(
            &s,
            P0,
            me,
            &[Cost::reveal_x_cards(
                ObjectFilter::card_in_hand().color(mtg_engine::mana::Color::White),
            )],
            Some(x),
        )
    };
    let two = costs(2);
    assert_eq!(two[0].count, 2);
    assert_eq!(two[0].candidates.len(), 2, "only the white cards");
    assert_eq!(two[0].description, "reveal 2 white cards from your hand");
    assert_eq!(
        costs(1)[0].description,
        "reveal a white card from your hand"
    );
    assert!(costs(0).is_empty());
    let none = activate_x(&s, P0, me, 0, vec![], reveal(&[]), 0).unwrap();
    assert_eq!(resolve_top(&none).player(P0).life, 20);
    // One card for X = 2, or a nonwhite card: refused.
    assert!(activate_x(&s, P0, me, 0, vec![], reveal(&lions[..1]), 2).is_err());
    assert!(activate_x(&s, P0, me, 0, vec![], reveal(&[lions[0], bears[0]]), 2).is_err());
    let s = resolve_top(&activate_x(&s, P0, me, 0, vec![], reveal(&lions), 2).unwrap());
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(s.player(P0).hand.len(), 3, "revealed cards stay in hand");
}

/// Rules 118.3 / 401.4: "Put a card from your hand on top of your library:
/// Return this creature to its owner's hand" (Leashling): the card named
/// in the payment goes on top; with an empty hand it can't be paid.
#[test]
fn rule_118_3_put_a_card_from_your_hand_on_top_of_your_library_as_a_cost() {
    let leash = cost_tester(
        "Leash",
        vec![Cost::put_on_top_of_library(
            ObjectFilter::card_in_hand().you_own(),
            1,
        )],
        Effect::ReturnToHand(Objects::This),
    );
    let s = Scenario::new()
        .permanent(P0, leash.clone())
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .build();
    let me = s.find_on_battlefield_named(P0, "Leash").unwrap();
    let bears = s.player(P0).hand[0];
    let info = &mtg_engine::queries::abilities(&s, me, None)[0];
    assert_eq!(info.costs[0].candidates, vec![bears]);
    let pay = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(bears)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], pay).unwrap());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Grizzly Bears");
    assert!(s.find_in_hand_named(P0, "Leash").is_some());
    let empty = Scenario::new().permanent(P0, leash).build();
    let me = empty.find_on_battlefield_named(P0, "Leash").unwrap();
    assert!(activate(&empty, P0, me, 0, vec![], Payment::default()).is_err());
}

/// Rule 602.2b / 205.3m: "Tap two untapped creatures you control that share
/// a creature type": two Elves pay, an Elf and a Bear don't.
#[test]
fn rule_602_2b_tap_creatures_that_share_a_creature_type() {
    let weight = cost_tester(
        "Weight",
        vec![
            Cost::tap_matching(ObjectFilter::creature().you_control(), 2)
                .sharing(SharedQuality::CreatureType),
        ],
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, weight)
        .battlefield(P0, &[LLANOWAR_ELVES, LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield_named(P0, "Weight").unwrap();
    let elves = s.find_all_on_battlefield(P0, &LLANOWAR_ELVES);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let tap = |ids: Vec<ObjectId>| Payment {
        additional: vec![AdditionalCost::Tap(ids)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, me, 0, vec![], tap(vec![elves[0], bears])).is_err());
    let s = resolve_top(&activate(&s, P0, me, 0, vec![], tap(elves.clone())).unwrap());
    assert_eq!(s.player(P0).life, 21);
    assert!(s.object(elves[0]).unwrap().tapped);
}

/// Rule 702.29a: "Cycling—Pay 2 life" (Street Wraith): a cycling cost that
/// isn't mana; paying it and discarding the card draws.
#[test]
fn rule_702_29a_cycling_with_a_cost_that_isnt_mana() {
    let wraith = CardDefinition::creature(
        OracleId::new("test-wraith"),
        "Wraith",
        "{3}{B}{B}",
        &["Wraith"],
        3,
        4,
    )
    .with_ability(Ability::cycling_with(
        "",
        vec![Cost::PayLife(2)],
        "Pay 2 life",
    ));
    let s = Scenario::new()
        .card_in_hand(P0, wraith)
        .library(P0, &[FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Wraith").unwrap();
    let index = ability_index(&s, card, "Cycling");
    let s = resolve_top(&activate(&s, P0, card, index, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 18);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard_named(P0, "Wraith").is_some());
}

/// Rules 118.12 / 701.9a: "Counter target spell unless its controller
/// discards their hand" (Perplex): the spell's controller pays by
/// discarding their whole hand (an action as the cost, with them as "that
/// player"), or the spell is countered.
#[test]
fn rule_118_12_unless_its_controller_discards_their_hand() {
    let perplex = CardDefinition::instant(OracleId::new("test-perplex"), "Test Perplex", "{0}")
        .spell(
            vec![TargetSpec::spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: None,
                    }),
                    payable: None,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        );
    let setup = || {
        let s = Scenario::new()
            .card_in_hand(P0, perplex.clone())
            .hand(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS, FOREST])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let bolt = s.stack[0].source_object();
        let card = s.find_in_hand_named(P0, "Test Perplex").unwrap();
        let s = cast_from(&s, P0, card, vec![Target::Object(bolt)], Payment::default()).unwrap();
        act(&s, GameAction::pass(P0))
    };
    let s = act(&setup(), GameAction::pass(P1));
    assert_prompt_readable("discard your hand as a cost", &s);
    // Paid: the hand is discarded, the Bolt resolves.
    let paid = option(&s, P0, 0);
    assert!(paid.player(P0).hand.is_empty());
    assert_eq!(
        paid.player(P0).graveyard.len(),
        3,
        "the two cards and Perplex"
    );
    let paid = resolve_top(&paid);
    assert_eq!(paid.player(P1).life, 17);
    // Not paid: countered.
    let refused = option(&s, P0, 1);
    assert_eq!(refused.player(P0).hand.len(), 2);
    assert_eq!(refused.player(P1).life, 20);
}

/// Rules 118.12 / 118.3: "At the beginning of your upkeep, sacrifice this
/// creature unless you return a land you control to its owner's hand"
/// (Living Tsunami): the chosen land returns; with no land it can't be
/// paid and the creature is sacrificed.
#[test]
fn rule_118_12_unless_you_return_a_land_you_control() {
    let land = ObjectFilter::permanent()
        .with_type(CardType::Land)
        .you_control();
    let tsunami = CardDefinition::creature(
        OracleId::new("test-tsunami"),
        "Test Tsunami",
        "{2}{U}{U}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: land.clone(),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                    payable: Some(Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(land),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    }),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("sacrifice this creature unless you return a land you control"),
    );
    let at_upkeep = |lands: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, tsunami.clone())
            .battlefield(P0, lands)
            .step(Step::Untap)
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| !s.stack.is_empty());
        resolve_top(&s)
    };
    let s = at_upkeep(&[FOREST, ISLAND]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = option(&s, P0, 0);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield_named(P0, "Test Tsunami").is_some());
    let s = at_upkeep(&[]);
    assert!(s.find_on_battlefield_named(P0, "Test Tsunami").is_none());
}

/// "As an additional cost to cast creature spells, you may pay any amount
/// of mana. If you do, that creature enters with that many additional
/// +1/+1 counters on it" (Chorus of the Conclave).
fn test_chorus() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-chorus"), "Test Chorus", "{0}").with_ability(
        Ability::Static(StaticAbility::OptionalManaForCounters {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            counter: CounterKind::PlusOnePlusOne,
        }),
    )
}

fn paying_for_counters(source: ObjectId, amount: u32) -> Payment {
    Payment {
        additional: vec![AdditionalCost::ManaForCounters { source, amount }],
        ..Payment::from_pool()
    }
}

/// Rules 118.8 / 601.2b / 601.2f / 614.1c / 122.6: an optional additional
/// cost of any amount of generic mana a permanent offers for the creature
/// spells its controller casts: the amount is added to the total cost, and
/// the creature enters with that many +1/+1 counters. The client is told
/// (`CastInfo::mana_for_counters`); a noncreature spell can't pay it; not
/// paying changes nothing; it must be paid in full.
#[test]
fn rule_118_8_an_optional_cost_of_any_amount_of_mana_for_counters() {
    let board = |mana: u32| {
        Scenario::new()
            .permanent(P0, test_chorus())
            .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
            .mana(P0, ManaType::Green, mana)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let s = board(5);
    let chorus = s.find_on_battlefield_named(P0, "Test Chorus").unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let info = mtg_engine::queries::cast_info(&s, bears, false).unwrap();
    assert_eq!(info.mana_for_counters.len(), 1);
    assert_eq!(info.mana_for_counters[0].source, chorus);
    assert!(!info.mana_for_counters[0].label.is_empty());
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        mtg_engine::queries::cast_info(&s, bolt, false)
            .unwrap()
            .mana_for_counters
            .is_empty(),
        "not a creature spell"
    );
    // {1}{G} plus 3: five green and the red.
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], paying_for_counters(chorus, 4)).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        4
    );
    assert_eq!(s.power(bears), Some(6));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    // Not enough mana for the amount named.
    let s = board(2);
    let chorus = s.find_on_battlefield_named(P0, "Test Chorus").unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(cast_from(&s, P0, bears, vec![], paying_for_counters(chorus, 2)).is_err());
    // Not paying: no counters.
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
    // A noncreature spell can't pay it.
    let s = board(2);
    let chorus = s.find_on_battlefield_named(P0, "Test Chorus").unwrap();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            bolt,
            vec![Target::Player(P1)],
            paying_for_counters(chorus, 1)
        )
        .is_err()
    );
}

/// Rules 614.1c / 611.3a: the counters come from the permanent's static
/// ability, which applies only while it's on the battlefield: if it leaves
/// before the creature spell resolves, the creature enters without them.
#[test]
fn rule_614_1c_mana_paid_for_counters_needs_the_source_as_it_enters() {
    let s = Scenario::new()
        .permanent(P0, test_chorus())
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[NATURALIZE])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Green, 2)
        .build();
    let chorus = s.find_on_battlefield_named(P0, "Test Chorus").unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(&s, P0, bears, vec![], paying_for_counters(chorus, 1)).unwrap();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = cast(
        &s,
        P1,
        &NATURALIZE,
        vec![Target::Object(chorus)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Rules 118.8 / 602.2b: "activated abilities of [these] cost an additional
/// 'Sacrifice a land' to activate": whoever activates one sacrifices a land
/// of theirs, a mana ability's activation included; a client is told.
#[test]
fn rule_118_8_an_additional_sacrifice_to_activate() {
    let suppression =
        CardDefinition::enchantment(OracleId::new("test-suppression"), "Suppression", "{0}")
            .with_ability(Ability::Static(
                StaticAbility::activation_cost_increase(ObjectFilter::creature(), "{0}")
                    .plus_costs(vec![Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    )]),
            ));
    let s = Scenario::new()
        .permanent(P1, suppression)
        .battlefield(P0, &[LLANOWAR_ELVES, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let sacrifice = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    let info = &queries::abilities(&s, elves, None)[0];
    assert_eq!(info.costs.len(), 1);
    assert_eq!(info.costs[0].candidates, vec![forest]);
    assert!(queries::can_activate(&s, P0, elves, 0));
    assert!(activate(&s, P0, elves, 0, vec![], Payment::default()).is_err());
    assert!(activate(&s, P0, elves, 0, vec![], sacrifice(island)).is_err());
    let next = activate(&s, P0, elves, 0, vec![], sacrifice(forest)).unwrap();
    assert_eq!(next.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(next.find_on_battlefield(P0, &FOREST), None);
}

/// Rules 118.9 / 701.20a: "you may reveal your hand rather than pay this
/// spell's mana cost": the opponent sees every other card in it, and it can
/// be paid with none.
#[test]
fn rule_701_20a_revealing_a_hand_as_a_cost() {
    let grant = || {
        CardDefinition::sorcery(OracleId::new("test-grant"), "Grant", "{5}")
            .with_ability(Ability::AlternativeCost {
                cost: ManaCost::default(),
                condition: None,
                additional: vec![Cost::RevealHand],
                spend_only_mana_from: None,
            })
            .spell(vec![], Effect::gain_life(1))
    };
    for others in [vec![], vec![FOREST, LLANOWAR_ELVES]] {
        let s = Scenario::new()
            .card_in_hand(P0, grant())
            .hand(P0, &others)
            .build();
        let card = s.find_in_hand_named(P0, "Grant").unwrap();
        let payment = Payment {
            alternative: Some(AlternativeCost::Printed),
            ..Payment::default()
        };
        assert!(cast_from(&s, P0, card, vec![], Payment::default()).is_err());
        let s = cast_from(&s, P0, card, vec![], payment).unwrap();
        for id in &s.player(P0).hand {
            assert_eq!(
                s.view_for(P1).object(*id).unwrap().card.name,
                s.object(*id).unwrap().card.name
            );
        }
        assert_eq!(resolve_top(&s).player(P0).life, 21);
    }
}

/// Rules 601.1a / 305.1 / 614.12: "creatures played by your opponents enter
/// tapped": a creature spell they cast, a creature land they played; not
/// one put onto the battlefield, nor one of yours.
#[test]
fn rule_601_1a_creatures_an_opponent_played() {
    let uphill = CardDefinition::enchantment(OracleId::new("test-uphill"), "Uphill", "{0}")
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature().played_by(ControllerFilter::Opponent),
        }));
    let put = CardDefinition::instant(OracleId::new("test-put"), "Put", "{0}").spell(
        vec![],
        Effect::put_onto_battlefield(Objects::Matching(
            ObjectFilter::card_in_graveyard().you_own(),
        )),
    );
    for (enchantment, tapped) in [(P1, true), (P0, false)] {
        let s = Scenario::new()
            .permanent(enchantment, uphill.clone())
            .hand(P0, &[DRYAD_ARBOR, LLANOWAR_ELVES, FOREST])
            .card_in_hand(P0, put.clone())
            .graveyard(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1)
            .build();
        let is_tapped = |s: &GameState, card: &OracleId| {
            let id = s.find_on_battlefield(P0, card).unwrap();
            s.object(id).unwrap().tapped
        };
        let forest = play_land(&s, P0, &FOREST);
        assert!(!is_tapped(&forest, &FOREST));
        let s = play_land(&s, P0, &DRYAD_ARBOR);
        assert_eq!(is_tapped(&s, &DRYAD_ARBOR), tapped);
        let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
        assert_eq!(is_tapped(&s, &LLANOWAR_ELVES), tapped);
        let id = s.find_in_hand_named(P0, "Put").unwrap();
        let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
        assert!(!is_tapped(&s, &BEAR_CUB));
    }
}

/// Rules 400.7d / 707.10: a creature type chosen as a cost to cast a
/// permanent spell is the permanent's chosen type, and a copy of the spell
/// has it too, as does the token it becomes.
#[test]
fn rule_400_7d_a_type_chosen_as_a_cost_stays_with_the_permanent() {
    let bears = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().chosen_type()),
        what: Aggregate::Count,
    };
    let caller = CardDefinition::creature(
        OracleId::new("test-caller"),
        "Caller",
        "{0}",
        &["Human"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::AdditionalCost(Cost::ChooseCreatureType))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: bears(),
            toughness: bears(),
        },
    ));
    let copy = CardDefinition::instant(OracleId::new("test-copy"), "Copy", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, caller)
        .card_in_hand(P0, copy)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .build();
    let id = s.find_in_hand_named(P0, "Caller").unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::CreatureType("Bear".to_string())],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, id, vec![], payment).unwrap();
    let copy = s.find_in_hand_named(P0, "Copy").unwrap();
    let to = vec![Target::Object(spell_at(&s, 0))];
    let s = resolve_stack(&cast_from(&s, P0, copy, to, Payment::default()).unwrap());
    let callers: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Caller")
        .map(|o| (s.power(o.id), s.toughness(o.id)))
        .collect();
    assert_eq!(callers, vec![(Some(2), Some(2)); 2]);
}

/// An enchantment with "[costs]: You gain 1 life."
fn gains_life_for(costs: Vec<Cost>) -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-altar"), "Test Altar", "{1}").with_ability(
        Ability::activated(costs, vec![], Effect::gain_life(1)).with_text("Gain 1 life."),
    )
}

/// Whether those costs can be paid with this many cards in hand and in the
/// library, and the state once they are.
fn paid(costs: Vec<Cost>, hand: usize, library: usize, life: i32) -> Option<GameState> {
    let s = Scenario::new()
        .permanent(P0, gains_life_for(costs))
        .hand(P0, &vec![FOREST; hand])
        .library(P0, &vec![SWAMP; library])
        .life(P0, life)
        .build();
    let altar = s.permanents_controlled_by(P0)[0];
    activate(&s, P0, altar, 0, vec![], Payment::default()).ok()
}

/// Rule 118.3: a cost is paid whole, so costs that draw on the same cards or
/// life need enough for all of them.
#[test]
fn costs_drawing_on_the_same_thing_need_enough_for_all() {
    let random = || vec![Cost::DiscardAtRandom, Cost::DiscardAtRandom];
    assert!(paid(random(), 1, 0, 20).is_none());
    assert_eq!(paid(random(), 3, 0, 20).unwrap().player(P0).hand.len(), 1);
    let two = || vec![Cost::DiscardCardsAtRandom(2)];
    assert!(paid(two(), 1, 0, 20).is_none());
    assert_eq!(paid(two(), 3, 0, 20).unwrap().player(P0).hand.len(), 1);
    let library = || vec![Cost::Mill(2), Cost::ExileTopOfLibrary(3)];
    assert!(paid(library(), 0, 4, 20).is_none());
    let s = paid(library(), 0, 6, 20).unwrap();
    assert_eq!(s.player(P0).library.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.exile.len(), 3);
    let life = || vec![Cost::PayLife(3), Cost::PayLife(3)];
    assert!(paid(life(), 0, 0, 5).is_none());
    assert_eq!(paid(life(), 0, 0, 7).unwrap().player(P0).life, 1);
}

/// Rules 118.3 / 119.4: whatever asks for the life: a computed amount, the
/// life chosen rather than mana, a Phyrexian symbol.
#[test]
fn life_costs_of_every_kind_add_up() {
    let amount = || vec![Cost::PayLifeAmount(Amount::Fixed(3)), Cost::PayLife(3)];
    assert!(paid(amount(), 0, 0, 5).is_none());
    assert_eq!(paid(amount(), 0, 0, 7).unwrap().player(P0).life, 1);
    let phyrexian = |life| {
        let costs = vec![
            Cost::Mana(ManaCost::parse("{R/P}").unwrap()),
            Cost::PayLife(3),
        ];
        let s = Scenario::new()
            .permanent(P0, gains_life_for(costs))
            .life(P0, life)
            .build();
        let altar = s.permanents_controlled_by(P0)[0];
        let payment = Payment {
            phyrexian_life: 1,
            ..Payment::default()
        };
        activate(&s, P0, altar, 0, vec![], payment)
    };
    assert!(phyrexian(4).is_err());
    assert_eq!(phyrexian(6).unwrap().player(P0).life, 1);
}

/// Rules 701.9b / 601.2b: nothing the payment names keeps a card out of a
/// random discard unless a cost asks for that card.
#[test]
fn a_card_cant_be_kept_from_a_random_discard() {
    let s = Scenario::new()
        .permanent(P0, gains_life_for(vec![Cost::DiscardAtRandom]))
        .hand(P0, &[FOREST, SWAMP])
        .build();
    let altar = s.permanents_controlled_by(P0)[0];
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    for named in [
        AdditionalCost::Exile(forest),
        AdditionalCost::Discard(forest),
    ] {
        let payment = Payment {
            additional: vec![named],
            ..Payment::default()
        };
        assert!(activate(&s, P0, altar, 0, vec![], payment).is_err());
    }
}

/// Rule 601.2h: costs with a random element are paid after the others, so a
/// card another cost returns to hand may be the one discarded.
#[test]
fn a_random_discard_is_paid_last() {
    let costs = vec![
        Cost::DiscardAtRandom,
        Cost::ReturnMatching {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            count: 1,
        },
    ];
    let mut s = Scenario::new()
        .permanent(P0, gains_life_for(costs))
        .battlefield(P0, &[FOREST])
        .hand(P0, &[SWAMP])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mut discarded = vec![];
    for _ in 0..20 {
        let payment = Payment {
            additional: vec![AdditionalCost::Return(forest)],
            ..Payment::default()
        };
        let after = activate(&s, P0, altar, 0, vec![], payment).unwrap();
        discarded.push(after.find_in_hand(P0, &SWAMP).is_none());
        s.rng.below(2);
    }
    assert!(discarded.contains(&true) && discarded.contains(&false));
}

/// Rule 603.2c: the cards one cost exiles are exiled at once.
#[test]
fn cards_exiled_from_the_library_for_a_cost_leave_together() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Exile)
                        .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text(
                "Whenever one or more cards are exiled from your library, gain that much life.",
            ),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, gains_life_for(vec![Cost::ExileTopOfLibrary(3)]))
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .build();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let s = activate(&s, P0, altar, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 2);
    assert_eq!(resolve_stack(&s).player(P0).life, 24);
}

/// Rules 118.1 / 107.4f: "pay enchanted creature's mana cost", Phyrexian
/// symbols included, which clients are told of; 118.6: a creature without a
/// mana cost has none to pay.
#[test]
fn paying_the_mana_cost_of_another_object() {
    let run = |cost: &str, green: u32, life: Option<u32>| {
        let creature =
            CardDefinition::creature(OracleId::new("test-model"), "Model", cost, &[], 1, 1);
        let altar = gains_life_for(vec![Cost::ManaCostOf(Objects::Matching(
            ObjectFilter::creature(),
        ))]);
        let s = Scenario::new()
            .permanent(P0, creature)
            .permanent(P0, altar)
            .mana(P0, ManaType::Green, green)
            .build();
        let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
        let symbols = queries::abilities(&s, altar, None)[0].phyrexian;
        let payment = Payment {
            phyrexian_life: life.unwrap_or(0),
            ..Payment::from_pool()
        };
        (symbols, activate(&s, P0, altar, 0, vec![], payment).ok())
    };
    assert!(run("{1}{G}", 1, None).1.is_none());
    assert!(run("{1}{G}", 2, None).1.is_some());
    assert!(run("{1}{R}", 2, None).1.is_none());
    assert!(run("{X}{G}", 1, None).1.is_some());
    assert!(run("", 5, None).1.is_none());
    let (symbols, paid) = run("{1}{R/P}", 1, Some(1));
    assert_eq!(symbols, 1);
    assert_eq!(paid.unwrap().player(P0).life, 18);
}

/// "Each spell that would cost less than three mana to cast costs three mana
/// to cast" (rule 601.2f): after every other change to the cost, the rest
/// generic; {X} and Phyrexian symbols count as they're paid.
#[test]
fn spells_cost_at_least_so_much_mana() {
    let sphere = CardDefinition::artifact(OracleId::new("test-sphere"), "Sphere", "{3}")
        .with_ability(Ability::Static(StaticAbility::MinimumTotalMana {
            spells: ObjectFilter::spell(),
            mana: 3,
        }));
    let spell = |cost: &str| {
        CardDefinition::sorcery(OracleId::new("test-spell"), "Spell", cost)
            .spell(vec![], Effect::gain_life(1))
    };
    let casts = |cost: &str, mana: u32, payment: Payment, x: u32| {
        let s = Scenario::new()
            .permanent(P1, sphere.clone())
            .card_in_hand(P0, spell(cost))
            .mana(P0, ManaType::Green, mana)
            .build();
        let card = s.find_in_hand_named(P0, "Spell").unwrap();
        let cast = GameAction::cast(P0, card).payment(payment).x(x).build();
        apply(&s, cast, &ApplyFlags::default())
            .ok()
            .map(|s| s.player(P0).mana_pool.total())
    };
    let pool = Payment::from_pool;
    for cost in ["{0}", "{G}", "{1}{G}", "{2}{G}", "{G}{G}{G}"] {
        assert_eq!(casts(cost, 3, pool(), 0), Some(0), "{cost}");
        assert_eq!(casts(cost, 2, pool(), 0), None, "{cost}");
    }
    assert_eq!(casts("{3}{G}", 4, pool(), 0), Some(0));
    assert_eq!(casts("{X}{G}", 3, pool(), 1), Some(0));
    assert_eq!(casts("{X}{G}", 2, pool(), 1), None);
    assert_eq!(casts("{X}{G}", 5, pool(), 4), Some(0));
    // Rule 107.4f: a symbol paid with life isn't mana.
    let life = || Payment {
        phyrexian_life: 1,
        ..pool()
    };
    assert_eq!(casts("{2}{G/P}", 3, life(), 0), Some(0));
    assert_eq!(casts("{2}{G/P}", 2, life(), 0), None);
    // Rule 107.4e: {2/W} is one white mana or two of any type.
    assert_eq!(casts("{1}{2/W}", 3, pool(), 0), Some(0));
    assert_eq!(casts("{1}{2/W}", 2, pool(), 0), None);
    assert_eq!(casts("{2/W}", 3, pool(), 0), Some(0));
}

/// "As an additional cost to cast this spell, you may pay {1}{R} and/or
/// {1}{G} any number of times. Destroy target creature. For each additional
/// {1}{R} or {1}{G} you paid, destroy another target creature. For each
/// additional {1}{G} you paid, you gain 1 life."
fn cull_paying_any_number_of_times() -> CardDefinition {
    let paid = |i| Amount::Quantity {
        of: Objects::This,
        what: Quantity::TimesPaid(i),
    };
    CardDefinition::instant(OracleId::new("test-cull"), "Cull", "{1}{R}")
        .with_ability(Ability::repeatable_additional_cost("{1}{R}"))
        .with_ability(Ability::repeatable_additional_cost("{1}{G}"))
        .spell(
            vec![TargetSpec::creature().exactly(Amount::Plus(
                Box::new(Amount::Minus(
                    Box::new(paid(0)),
                    Box::new(Amount::Scaled(Box::new(paid(1)), -1)),
                )),
                1,
            ))],
            Effect::seq(vec![
                Effect::Destroy(Objects::EachTarget),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: paid(1),
                },
            ]),
        )
}

/// Rules 118.8 / 601.2b / 601.2f: an additional cost paid any number of
/// times adds its mana each time, and the spell's number of targets counts
/// them. It isn't kicker, and a cost the spell doesn't have can't be paid.
#[test]
fn rule_118_8_an_additional_cost_paid_any_number_of_times() {
    let s = Scenario::new()
        .card_in_hand(P0, cull_paying_any_number_of_times())
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let id = s.find_in_hand_named(P0, "Cull").unwrap();
    let bears = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let cast_with = |costs: &[(usize, u32)], targets: usize| {
        let mut p = Payment::from_pool();
        p.additional = costs
            .iter()
            .map(|&(instance, times)| AdditionalCost::Repeatable { instance, times })
            .collect();
        let targets = bears[..targets]
            .iter()
            .map(|b| Target::Object(*b))
            .collect();
        cast_from(&s, P0, id, targets, p)
    };
    let info = queries::cast_info(&s, id, false).unwrap();
    assert_eq!(info.repeatable, vec!["{1}{R}", "{1}{G}"]);
    // Rule 601.2c: a client asks for the targets with the times it's paid.
    let query = queries::TargetQuery {
        repeated: vec![1, 2],
        ..queries::TargetQuery::spell(id)
    };
    let options = queries::target_options(&s, P0, &query).unwrap();
    assert_eq!(options[0].max_count, Some(4));
    // Not paid at all: {1}{R}, one target.
    let once = cast_with(&[], 1).unwrap();
    assert_eq!(once.player(P0).mana_pool.total(), 6);
    assert!(cast_with(&[], 2).is_err());
    assert_eq!(resolve_top(&once).player(P0).life, 20);
    // {1}{R} once and {1}{G} twice: {4}{R}{R}{G}{G}, four targets.
    assert!(cast_with(&[(0, 1), (1, 2)], 3).is_err());
    let paid = cast_with(&[(0, 1), (1, 2)], 4).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 0);
    let done = resolve_top(&paid);
    assert!(done.find_all_on_battlefield(P1, &BEAR_CUB).is_empty());
    assert_eq!(done.player(P0).life, 22);
    // More than there's mana for, a cost it hasn't, or one named twice.
    assert!(cast_with(&[(1, 4)], 4).is_err());
    assert!(cast_with(&[(2, 1)], 2).is_err());
    assert!(cast_with(&[(0, 1), (0, 1)], 3).is_err());
}

/// Rule 707.10: a copy of the spell was paid for as often as the spell.
#[test]
fn rule_707_10_a_copy_keeps_the_times_a_cost_was_paid() {
    let paid = Amount::Quantity {
        of: Objects::This,
        what: Quantity::TimesPaid(0),
    };
    let feast = CardDefinition::instant(OracleId::new("test-feast"), "Feast", "{0}")
        .with_ability(Ability::repeatable_additional_cost("{1}"))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: paid,
            },
        );
    let echo = CardDefinition::instant(OracleId::new("test-echo"), "Echo", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::copy_spell(0));
    let s = Scenario::new()
        .card_in_hand(P0, feast)
        .card_in_hand(P0, echo)
        .mana(P0, ManaType::Red, 3)
        .build();
    let mut p = Payment::from_pool();
    p.additional = vec![AdditionalCost::Repeatable {
        instance: 0,
        times: 3,
    }];
    let id = s.find_in_hand_named(P0, "Feast").unwrap();
    let s = cast_from(&s, P0, id, vec![], p).unwrap();
    let spell = Target::Object(s.stack[0].source_object());
    let id = s.find_in_hand_named(P0, "Echo").unwrap();
    let s = cast_from(&s, P0, id, vec![spell], Payment::default()).unwrap();
    assert_eq!(resolve_stack(&s).player(P0).life, 26);
}

/// Rules 107.4 / 118.8 / 601.2f: "spells cost an additional 'Sacrifice a
/// Swamp' to cast for each black mana symbol in their mana costs", and the
/// same for activated abilities by their activation costs: whoever casts or
/// activates pays, a hybrid symbol counts, and it's the card's mana cost
/// that counts, even when it isn't paid (118.9c).
#[test]
fn rule_118_8_an_additional_cost_for_each_mana_symbol() {
    let swamp =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control());
    let everything = || ObjectFilter::in_zone(FilterZone::Any);
    let drought = CardDefinition::enchantment(OracleId::new("test-drought"), "Drought", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::SpellCostsAlso {
                spells: everything(),
                costs: vec![swamp()],
                per_symbol: None,
            }
            .for_each_symbol(Color::Black),
        ))
        .with_ability(Ability::Static(
            StaticAbility::activation_cost_increase(everything(), "{0}")
                .plus_costs(vec![swamp()])
                .for_each_symbol(Color::Black),
        ));
    let gain = |id: &str, cost: &str| {
        CardDefinition::instant(OracleId::new(id), id, cost).spell(vec![], Effect::gain_life(1))
    };
    let shade = CardDefinition::creature(OracleId::new("test-shade"), "Shade", "{B}", &[], 1, 1)
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{B}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ))
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        ));
    let s = Scenario::new()
        .permanent(P1, drought)
        .permanent(P0, shade)
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .card_in_hand(P0, gain("dark", "{1}{B}{B/R}"))
        .card_in_hand(P0, gain("light", "{1}{W}"))
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::White, 3)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let paying = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|i| AdditionalCost::Sacrifice(*i)).collect(),
        ..Payment::from_pool()
    };
    let dark = s.find_in_hand_named(P0, "dark").unwrap();
    let light = s.find_in_hand_named(P0, "light").unwrap();
    assert_eq!(queries::cast_info(&s, dark, false).unwrap().costs.len(), 2);
    assert!(cast_from(&s, P0, dark, vec![], paying(&[])).is_err());
    assert!(cast_from(&s, P0, dark, vec![], paying(&swamps[..1])).is_err());
    assert!(cast_from(&s, P0, dark, vec![], paying(&[swamps[0], forest])).is_err());
    let cast_it = cast_from(&s, P0, dark, vec![], paying(&swamps)).unwrap();
    assert!(cast_it.find_all_on_battlefield(P0, &SWAMP).is_empty());
    assert!(cast_from(&s, P0, light, vec![], paying(&[])).is_ok());

    let shade = s.find_on_battlefield_named(P0, "Shade").unwrap();
    assert_eq!(queries::abilities(&s, shade, None)[0].costs.len(), 1);
    assert!(activate(&s, P0, shade, 0, vec![], paying(&[])).is_err());
    let once = activate(&s, P0, shade, 0, vec![], paying(&swamps[..1])).unwrap();
    assert_eq!(once.find_all_on_battlefield(P0, &SWAMP).len(), 1);
    assert!(activate(&s, P0, shade, 1, vec![], paying(&[])).is_ok());
    // With no Swamp left, neither can be done, and a client is told so.
    let none = resolve_stack(&cast_it);
    assert!(!queries::can_activate(&none, P0, shade, 0));
    assert!(queries::can_activate(&none, P0, shade, 1));
}

/// Rules 107.3a / 118.3: "As an additional cost to cast this spell, return X
/// Swamps you control to their owner's hand": exactly as many as the X
/// announced, each a permanent the caster controls.
#[test]
fn return_x_permanents_as_an_additional_cost() {
    let harvest = CardDefinition::sorcery(OracleId::new("test-harvest"), "Harvest", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ReturnX(
            ObjectFilter::permanent().subtype("Swamp"),
        )))
        .spell(
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, harvest)
        .battlefield(P0, &[SWAMP, SWAMP, FOREST])
        .battlefield(P1, &[SWAMP])
        .build();
    let harvest = s.find_in_hand_named(P0, "Harvest").unwrap();
    let mine: Vec<ObjectId> = s.permanents_controlled_by(P0);
    let theirs = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let cast = |x: u32, returned: &[ObjectId]| {
        let payment = Payment {
            additional: returned
                .iter()
                .copied()
                .map(AdditionalCost::Return)
                .collect(),
            ..Payment::default()
        };
        let action = GameAction::cast(P0, harvest)
            .targets(vec![Target::Player(P1)])
            .x(x)
            .payment(payment)
            .build();
        apply(&s, action, &ApplyFlags::NONE)
    };
    assert!(cast(2, &mine[..1]).is_err(), "too few");
    assert!(cast(1, &mine[..2]).is_err(), "too many");
    assert!(cast(2, &[mine[0], mine[0]]).is_err(), "the same one twice");
    assert!(cast(1, &mine[2..]).is_err(), "not a Swamp");
    assert!(cast(1, &[theirs]).is_err(), "not theirs to return");
    assert_eq!(resolve_top(&cast(0, &[]).unwrap()).player(P1).life, 20);
    let s = cast(2, &mine[..2]).unwrap();
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(resolve_top(&s).player(P1).life, 18);
}

/// Rules 601.2c / 601.2f: "As an additional cost to cast this spell, pay 3
/// life for each target": counted from the targets chosen, and more than
/// the player has can't be paid (119.4).
#[test]
fn a_life_cost_for_each_target() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Purge", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::PayLifeAmount(
            Amount::Scaled(Box::new(Amount::TargetsChosen), 3),
        )))
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::Destroy(Objects::EachTarget),
        );
    let s = Scenario::new()
        .life(P0, 7)
        .card_in_hand(P0, purge)
        .battlefield(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .build();
    let purge = s.find_in_hand_named(P0, "Purge").unwrap();
    let bears: Vec<Target> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .map(Target::Object)
        .collect();
    let cast = |n: usize| cast_from(&s, P0, purge, bears[..n].to_vec(), Payment::default());
    assert_eq!(cast(0).unwrap().player(P0).life, 7);
    assert_eq!(cast(2).unwrap().player(P0).life, 1);
    assert!(cast(3).is_err());
}

/// Rules 601.2a / 601.2h: "As an additional cost to cast this spell, discard
/// your hand": the spell itself is no longer in it.
#[test]
fn a_spell_that_discards_your_hand_isnt_discarded() {
    let spite = CardDefinition::instant(OracleId::new("test-spite"), "Spite", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardHand))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, spite)
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .build();
    let spite = s.find_in_hand_named(P0, "Spite").unwrap();
    let s = cast_from(&s, P0, spite, vec![], Payment::default()).unwrap();
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(resolve_top(&s).player(P0).life, 21);
}

/// "As an additional cost to cast this spell, choose a number between 0 and
/// 5" (rule 601.2b): announced as X, refused outside the range, and read by
/// the spell.
#[test]
fn rule_601_2b_choosing_a_number_as_an_additional_cost() {
    let spell = CardDefinition::instant(OracleId::new("test-number"), "Number", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::ChooseX { min: 1, max: 5 }))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Number").unwrap();
    let choosing = |x| {
        apply(
            &s,
            GameAction::cast(P0, card).x(x).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(choosing(0).is_err());
    assert!(choosing(6).is_err());
    assert_eq!(resolve_top(&choosing(1).unwrap()).player(P0).life, 21);
    assert_eq!(resolve_top(&choosing(5).unwrap()).player(P0).life, 25);
    assert!(
        mtg_engine::queries::cast_info(&s, card, false)
            .unwrap()
            .has_x
    );
    assert!(mtg_engine::queries::can_cast(&s, card, false, None));
}

/// Rule 107.3c: "X is the number of creature cards in an opponent's
/// graveyard as you cast this spell": no other X can be announced, and X is
/// that number even if its mana cost isn't paid.
#[test]
fn rule_107_3c_x_defined_by_a_spells_text() {
    let toll = CardDefinition::sorcery(OracleId::new("test-toll"), "Test Toll", "{X}{B}")
        .with_ability(Ability::CastOnly(Condition::XIs(Box::new(
            Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::Opponent),
                ),
                what: Aggregate::Count,
            },
        ))))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let free_spells = CardDefinition::enchantment(OracleId::new("test-free"), "Free Spells", "{0}")
        .with_ability(Ability::Static(
            StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell(), Who::You),
        ));
    let base = Scenario::new()
        .card_in_hand(P0, toll)
        .graveyard(P1, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Black, 6);
    let cast_with = |s: &GameState, x: u32, payment: Payment| {
        let card = s.find_in_hand_named(P0, "Test Toll").unwrap();
        apply(
            s,
            GameAction::cast(P0, card).x(x).payment(payment).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = base.clone().build();
    for x in [0, 1, 3] {
        assert!(cast_with(&s, x, Payment::from_pool()).is_err(), "X is 2");
    }
    let s = resolve_top(&cast_with(&s, 2, Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.player(P0).mana_pool.total(), 3);

    let s = base.permanent(P0, free_spells).build();
    let s = cast_with(&s, 0, free()).unwrap();
    assert_eq!(s.object(spell_at(&s, 0)).unwrap().x, 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22, "X is still 2");
    assert_eq!(s.player(P0).mana_pool.total(), 6);
}

/// Rules 107.3a / 601.2b / 701.9a: "discard X creature cards": X announced
/// as the spell is cast, each card discarded a creature card, X of them.
#[test]
fn discarding_x_cards_of_a_kind_as_a_cost() {
    let tide = CardDefinition::sorcery(OracleId::new("test-tide"), "Tide", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardXMatching(
            ObjectFilter::card_in_hand().with_type(CardType::Creature),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        );
    let s = Scenario::new()
        .card_in_hand(P0, tide)
        .hand(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST])
        .build();
    let card = s.find_in_hand_named(P0, "Tide").unwrap();
    let find = |c| s.find_in_hand(P0, c).unwrap();
    let (bears, lions, forest) = (find(&GRIZZLY_BEARS), find(&SAVANNAH_LIONS), find(&FOREST));
    let cast_x = |x: u32, ids: &[ObjectId]| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment {
                    additional: ids.iter().map(|id| AdditionalCost::Discard(*id)).collect(),
                    ..Payment::default()
                })
                .x(x)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_x(2, &[bears, forest]).is_err(), "not a creature card");
    assert!(cast_x(2, &[bears]).is_err(), "exactly X cards");
    let paid = resolve_top(&cast_x(2, &[bears, lions]).unwrap());
    assert_eq!(paid.player(P0).life, 22);
    assert_eq!(paid.player(P0).hand, vec![forest]);
    assert_eq!(resolve_top(&cast_x(0, &[]).unwrap()).player(P0).life, 20);
    // The client is shown what to discard, and only creature cards for it.
    let info = queries::cast_info(&s, card, false).unwrap();
    let cost = info
        .costs
        .iter()
        .find(|c| c.kind == queries::CostChoiceKind::DiscardX)
        .unwrap();
    assert_eq!(cost.description, "discard X creature cards");
    assert_eq!(cost.candidates, vec![bears, lions]);
}

/// "Discard X cards at random" (rules 601.2b, 701.9b, 118.3): X is announced,
/// is no more than the cards in hand, and is what the effect reads.
#[test]
fn discarding_x_cards_at_random() {
    let altar = CardDefinition::enchantment(OracleId::new("test-dreams"), "Test Dreams", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardXAtRandom],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            )
            .with_text("Gain X life."),
        );
    let s = Scenario::new()
        .permanent(P0, altar)
        .hand(P0, &[FOREST, SWAMP, PLAINS])
        .build();
    let altar = s.permanents_controlled_by(P0)[0];
    let info = &queries::abilities(&s, altar, None)[0];
    assert!(info.has_x);
    let discarding = |x| {
        let it = GameAction::activate(P0, altar, 0).x(x).build();
        apply(&s, it, &ApplyFlags::NONE)
    };
    assert!(discarding(4).is_err());
    let two = discarding(2).unwrap();
    assert_eq!(two.player(P0).hand.len(), 1);
    assert_eq!(two.player(P0).graveyard.len(), 2);
    assert_eq!(resolve_top(&two).player(P0).life, 22);
    assert_eq!(discarding(0).unwrap().player(P0).hand.len(), 3);
}

/// "Put three cards from your graveyard on the bottom of your library" as a
/// cost (rules 118.3, 401.4): three different ones, in the order named, the
/// last lowest.
#[test]
fn putting_cards_from_the_graveyard_on_the_bottom_as_a_cost() {
    let cost = Cost::put_on_bottom_of_library(ObjectFilter::card_in_graveyard().you_own(), 3);
    let with = |graveyard: &[OracleId]| {
        Scenario::new()
            .permanent(P0, gains_life_for(vec![cost.clone()]))
            .graveyard(P0, graveyard)
            .library(P0, &[FOREST])
            .build()
    };
    let few = with(&[SWAMP, PLAINS]);
    assert!(!queries::can_activate(
        &few,
        P0,
        few.permanents_controlled_by(P0)[0],
        0
    ));
    let s = with(&[SWAMP, PLAINS, ISLAND, MOUNTAIN]);
    let altar = s.permanents_controlled_by(P0)[0];
    let cards: Vec<ObjectId> = s.player(P0).graveyard.to_vec();
    let putting = |ids: &[ObjectId]| {
        let payment = Payment {
            additional: ids
                .iter()
                .map(|id| AdditionalCost::PutIntoGraveyard(*id))
                .collect(),
            ..Payment::default()
        };
        activate(&s, P0, altar, 0, vec![], payment)
    };
    assert!(putting(&cards[..2]).is_err());
    assert!(putting(&[cards[0], cards[0], cards[1]]).is_err());
    let after = putting(&[cards[2], cards[0], cards[1]]).unwrap();
    assert_eq!(after.player(P0).graveyard.len(), 1);
    let names: Vec<String> = after
        .player(P0)
        .library
        .iter()
        .map(|id| after.object(*id).unwrap().card.name.clone())
        .collect();
    let from_the_top: Vec<&str> = if names[0] == "Forest" {
        names.iter().map(String::as_str).collect()
    } else {
        names.iter().rev().map(String::as_str).collect()
    };
    assert_eq!(from_the_top, ["Forest", "Island", "Swamp", "Plains"]);
}

/// Rules 118.3c / 608.2g: a spell cast "if able" that needs mana (a tax on a
/// free cast) must be cast with the mana in the pool, but nobody has to
/// activate mana abilities for it (Wild Evocation's rulings).
#[test]
fn cast_if_able_never_makes_a_player_activate_mana_abilities() {
    let at_the_choice = |lands: &[OracleId], tapped_in_response: bool| {
        let s = Scenario::new()
            .turn(3)
            .step(Step::Upkeep)
            .battlefield(P0, &[OMEN_MACHINE, THALIA_GUARDIAN_OF_THRABEN])
            .battlefield(P0, lands)
            .library(P0, &[LIGHTNING_BOLT])
            .build();
        let mut s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
        if tapped_in_response {
            let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
            s = act(&s, GameAction::activate(P0, mountain, 0).build());
        }
        resolve_top(&s)
    };
    let decline = |s: &GameState| {
        assert!(queries::pending_cast(s).is_some());
        apply(
            s,
            GameAction::ChooseOption {
                player: P0,
                option: 0,
            },
            &ApplyFlags::NONE,
        )
    };
    let label = |s: &GameState| queries::choice_labels(s)[0].clone();

    let s = at_the_choice(&[], false);
    assert!(decline(&s).is_ok(), "{{1}} can't be paid");
    assert_eq!(label(&s), "It can't be cast");

    let s = at_the_choice(&[MOUNTAIN], false);
    assert!(decline(&s).is_ok(), "they needn't tap the Mountain");
    assert_eq!(label(&s), "Don't activate mana abilities for it");

    let s = at_the_choice(&[MOUNTAIN], true);
    assert!(decline(&s).is_err(), "the mana they have pays for it");
}

/// Rules 201.5a / 118.3: "[Cost], Exile [this Equipment]" in an ability it
/// grants names that one object: whoever controls the equipped creature
/// activates the ability and exiles it, whoever controls the Equipment
/// (only a sacrifice needs its controller, 701.21a).
#[test]
fn an_equipment_another_player_controls_is_exiled_for_the_ability_it_grants() {
    let ring = CardDefinition::equipment(OracleId::new("Ring"), "Ring", "{1}", "{1}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::activated(
                vec![Cost::ExileMatching(
                    ObjectFilter::permanent().with(Predicate::Source(SourceRelation::Granter)),
                )],
                vec![],
                Effect::gain_life(3),
            )),
        }),
    );
    let mut s = Scenario::new()
        .active_player(P1)
        .permanent(P0, ring.clone())
        .permanent(P0, ring)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let rings: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Ring")
        .map(|o| o.id)
        .collect();
    s.object_mut(rings[0]).unwrap().attached_to = Some(bear);
    let index = s
        .ability_list(bear)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let exiling = |ring: ObjectId| {
        apply(
            &s,
            GameAction::activate(P1, bear, index)
                .payment(Payment {
                    additional: vec![AdditionalCost::Exile(ring)],
                    ..Payment::default()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(exiling(rings[1]).is_err(), "only the one granting it");
    let s = exiling(rings[0]).unwrap();
    assert!(s.object(rings[0]).is_none());
    assert_eq!(s.exile.len(), 1);
    assert_eq!(resolve_top(&s).player(P1).life, 23);
}

/// Rule 903.4f: a cost that refers to the color identity of a player's
/// commander is unpayable for a player without one.
#[test]
fn a_cost_naming_a_commanders_color_identity_is_unpayable() {
    let room = CardDefinition::land(OracleId::new("test-room"), "Test Room").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::PayLifeForCommanderColors],
            vec![],
            Effect::draw(1),
        ),
    );
    let s = Scenario::new().permanent(P0, room).build();
    let room = s.permanents().next().unwrap().id;
    assert!(activate(&s, P0, room, 0, vec![], Payment::default()).is_err());
}

/// Rules 602.2b / 601.2f / 118.7a-d: "this ability costs {4}{B} less to
/// activate if [condition]": the {B} takes a black symbol off, then generic
/// mana when the cost has no black one left (118.7c); only while the
/// condition holds.
#[test]
fn an_activation_cost_reduced_by_colored_mana() {
    let position = |cost: &str, less: &str, life: i32| {
        let ability = ActivatedAbility::new(
            vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .costing_mana_less_if(
            less,
            Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 21,
            },
        );
        let kami = CardDefinition::artifact(OracleId::new("test-kami"), "Test Kami", "{0}")
            .with_ability(Ability::Activated(ability));
        Scenario::new()
            .permanent(P0, kami)
            .life(P0, life)
            .battlefield(P0, &[SWAMP, FOREST])
            .build()
    };
    // The lands tapped for it.
    let paid = |s: &GameState| {
        let me = s.find_on_battlefield_named(P0, "Test Kami").unwrap();
        let action = GameAction::activate(P0, me, 0).build();
        let s = act(s, queries::auto_payment(s, &action).ok()?);
        Some(s.permanents().filter(|o| o.tapped).count())
    };
    assert_eq!(paid(&position("{4}{B}", "{4}{B}", 21)), Some(0));
    assert_eq!(paid(&position("{4}{B}", "{4}{B}", 20)), None);
    assert_eq!(paid(&position("{1}{B}", "{B}", 20)), Some(2));
    assert_eq!(paid(&position("{1}{B}", "{B}", 21)), Some(1));
    // {B}{B} less than {2}{B}: the second {B} reduces generic mana.
    assert_eq!(paid(&position("{2}{B}", "{B}{B}", 21)), Some(1));
    assert_eq!(paid(&position("{2}{G}", "{4}{B}", 21)), Some(1), "{{G}}");
}

/// Rules 118.8 / 601.2b: "sacrifice a creature or sacrifice a modified
/// creature. ... If the modified creature was sacrificed, draw a card": the
/// option paid is what's asked about, not what the creature sacrificed for
/// the other option was; a copy of the spell has the same (707.10).
#[test]
fn which_option_of_a_cost_was_paid() {
    let throwdown =
        CardDefinition::sorcery(OracleId::new("test-throwdown"), "Test Throwdown", "{0}")
            .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
                Cost::SacrificeMatching(ObjectFilter::creature()),
                Cost::SacrificeMatching(ObjectFilter::creature().modified(true)),
            ])))
            .spell(
                vec![],
                Effect::when(Condition::CostOptionPaid(1), Effect::gain_life(1)),
            );
    let copier = CardDefinition::instant(OracleId::new("test-copier"), "Test Copier", "{0}").spell(
        vec![TargetSpec::spell()],
        Effect::copy_spell(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .card_in_hand(P0, throwdown)
        .card_in_hand(P0, copier)
        .build();
    let card = s.find_in_hand_named(P0, "Test Throwdown").unwrap();
    let (cub, lions) = (bf(&s, P0, &BEAR_CUB), bf(&s, P0, &SAVANNAH_LIONS));
    let cast = |option: usize, creature: ObjectId| {
        let named = vec![
            AdditionalCost::OneOf(option),
            AdditionalCost::Sacrifice(creature),
        ];
        cast_from(&s, P0, card, vec![], with_additional(named))
    };
    assert!(cast(1, lions).is_err(), "the Lions aren't modified");
    let modified = cast(1, cub).unwrap();
    assert_eq!(resolve_top(&modified).player(P0).life, 21);
    let any = cast(0, cub).unwrap();
    assert_eq!(resolve_top(&any).player(P0).life, 20, "the first option");

    let spell = spell_at(&modified, 0);
    let copier = modified.find_in_hand_named(P0, "Test Copier").unwrap();
    let copied = cast_from(
        &modified,
        P0,
        copier,
        vec![Target::Object(spell)],
        Payment::default(),
    )
    .unwrap();
    assert_eq!(resolve_stack(&copied).player(P0).life, 22, "and its copy");
}

// ----- "For each {B} in a cost, you may pay 2 life rather than pay that mana" -

/// A permanent with "for each {B} in a cost, you may pay 2 life rather than
/// pay that mana".
fn black_blooded() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("test-blood"), "Test Blood", "{0}")
        .with_ability(Ability::Static(StaticAbility::PayLifeForMana(Color::Black)))
}

/// Paying `n` symbols with life.
fn with_life(n: u32) -> Payment {
    Payment {
        phyrexian_life: n,
        ..Payment::from_pool()
    }
}

/// Paying these symbols with life.
fn with_life_for(cost: &str) -> Payment {
    let symbols = ManaCost::parse(cost).unwrap().symbols;
    Payment {
        phyrexian_life: symbols.len() as u32,
        life_for: symbols,
        ..Payment::from_pool()
    }
}

/// Casts a sorcery with this mana cost from a position with this mana, with
/// the ability on P0's side: the life and mana it leaves.
fn paid_in_blood(
    cost: &str,
    mana: &[(ManaType, u32)],
    payment: Payment,
) -> Result<(i32, u32), InvalidAction> {
    let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Spell", cost)
        .spell(vec![], Effect::gain_life(1));
    let mut scenario = Scenario::new()
        .permanent(P0, black_blooded())
        .card_in_hand(P0, spell);
    for (kind, n) in mana {
        scenario = scenario.mana(P0, *kind, *n);
    }
    let s = scenario.build();
    let card = s.find_in_hand_named(P0, "Spell").unwrap();
    let cast = cast_from(&s, P0, card, vec![], payment)?;
    let p = cast.player(P0);
    Ok((p.life, p.mana_pool.total()))
}

/// Rules 601.2h / 107.4a-b: a spell's {B}s, each paid with mana or 2 life,
/// never its generic mana or another color, and only by the ability's
/// controller, with the life (119.4).
#[test]
fn life_for_each_black_mana_of_a_spell() {
    let black = |n| [(ManaType::Black, n)];
    assert_eq!(
        paid_in_blood("{1}{B}{B}", &black(3), with_life(0)),
        Ok((20, 0))
    );
    assert_eq!(
        paid_in_blood("{1}{B}{B}", &black(3), with_life(1)),
        Ok((18, 1))
    );
    assert_eq!(
        paid_in_blood("{1}{B}{B}", &black(1), with_life(2)),
        Ok((16, 0))
    );
    assert!(paid_in_blood("{1}{B}{B}", &black(1), with_life(3)).is_err());
    assert!(paid_in_blood("{1}{B}{B}", &black(0), with_life(2)).is_err());
    assert!(paid_in_blood("{1}{R}", &black(1), with_life(1)).is_err());

    let s = Scenario::new()
        .permanent(P1, black_blooded())
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand(P0, &MURDER).unwrap();
    let cub = vec![Target::Object(bf(&s, P1, &BEAR_CUB))];
    assert!(cast_from(&s, P0, card, cub.clone(), with_life(1)).is_err());
    let s = Scenario::new()
        .permanent(P0, black_blooded())
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .life(P0, 3)
        .build();
    let card = s.find_in_hand(P0, &MURDER).unwrap();
    let cub = vec![Target::Object(bf(&s, P1, &BEAR_CUB))];
    assert!(cast_from(&s, P0, card, cub.clone(), with_life(1)).is_ok());
    assert!(cast_from(&s, P0, card, cub, with_life(2)).is_err());
}

/// Rules 118.13 / 107.4e-f: a symbol that may be paid with {B}, such as
/// {B/R}, {2/B} or {B/P}, may be paid with life too; with several, the
/// player says which (`Payment::life_for`).
#[test]
fn life_for_a_symbol_black_mana_could_pay() {
    let red = |n| [(ManaType::Red, n)];
    for cost in ["{R}{B/R}", "{R}{2/B}", "{R}{B/P}", "{R}{B/G/P}"] {
        assert_eq!(paid_in_blood(cost, &red(1), with_life(1)), Ok((18, 0)));
    }
    assert!(paid_in_blood("{R}{R/G}", &red(1), with_life(1)).is_err());
    // {B} first, unless told.
    let one_of_two = |payment| paid_in_blood("{B}{B/R}", &red(1), payment);
    assert_eq!(one_of_two(with_life(1)), Ok((18, 0)));
    assert_eq!(one_of_two(with_life_for("{B}")), Ok((18, 0)));
    assert!(one_of_two(with_life_for("{B/R}")).is_err(), "red for {{B}}");
    let black = [(ManaType::Black, 1)];
    assert_eq!(
        paid_in_blood("{B}{B/R}", &black, with_life_for("{B/R}")),
        Ok((18, 0))
    );
    assert!(paid_in_blood("{B}{G/P}", &black, with_life(1)).is_err());
    assert_eq!(
        paid_in_blood("{B}{G/P}", &black, with_life_for("{G/P}")),
        Ok((18, 0))
    );
    assert!(paid_in_blood("{B}{G/P}", &black, with_life_for("{B}{B}")).is_err());
    let miscounted = Payment {
        phyrexian_life: 2,
        ..with_life_for("{B}")
    };
    assert!(paid_in_blood("{B}{G/P}", &black, miscounted).is_err());
}

/// Rules 602.2b / 605.3a / 118.13b-c / 116.2b / 118.12: {B} in the cost of an
/// activated ability, of a mana ability activated while paying, of a special
/// action (a morph cost) and in one paid as an effect resolves.
#[test]
fn life_for_each_black_mana_in_other_costs() {
    let font = CardDefinition::artifact(OracleId::new("test-font"), "Test Font", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{B}{B}").unwrap())],
            vec![],
            Effect::gain_life(5),
        ))
        .with_ability(Ability::mana_ability(
            vec![Cost::Mana(ManaCost::parse("{B}").unwrap()), Cost::Tap],
            Effect::add_mana(ManaType::Green),
        ));
    let morph = CardDefinition::creature(
        OracleId::new("test-morph"),
        "Test Morph",
        "{5}",
        &["Zombie"],
        5,
        5,
    )
    .with_ability(Ability::morph("{B}{B}"));
    let tithe = CardDefinition::sorcery(OracleId::new("test-tithe"), "Test Tithe", "{G}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{B}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::gain_life(10))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .permanent(P0, black_blooded())
        .permanent(P0, font)
        .card_in_hand(P0, morph)
        .card_in_hand(P0, tithe)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let font = s.find_on_battlefield_named(P0, "Test Font").unwrap();
    let activated = activate(&s, P0, font, 0, vec![], with_life(2)).unwrap();
    assert_eq!(activated.player(P0).life, 16);
    assert!(activate(&s, P0, font, 0, vec![], with_life(1)).is_err());

    // The Font's mana, its {B} paid with life, pays for the Tithe.
    let tithe = s.find_in_hand_named(P0, "Test Tithe").unwrap();
    let mut source = ManaSource::new(font, 1, None);
    let paying = |source: &ManaSource| Payment {
        mana_sources: vec![source.clone()],
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, tithe, vec![], paying(&source)).is_err());
    source.life = 1;
    let cast = cast_from(&s, P0, tithe, vec![], paying(&source)).unwrap();
    assert_eq!(cast.player(P0).life, 18);
    // "You may pay {B}": as it resolves, with the 3 colorless floating.
    let asked = resolve_top(&cast);
    let pay = |payment| {
        let action = GameAction::PayCost {
            player: P0,
            payment: Some(payment),
        };
        apply(&asked, action, &ApplyFlags::NONE)
    };
    assert!(pay(with_life(0)).is_err());
    let paid = pay(with_life(1)).unwrap();
    assert_eq!(paid.player(P0).life, 26);
    assert_eq!(paid.player(P0).mana_pool.total(), 3);
    let action = GameAction::PayCost {
        player: P0,
        payment: Some(Payment::default()),
    };
    let auto = queries::auto_payment(&asked, &action).unwrap();
    assert!(apply(&asked, auto, &ApplyFlags::NONE).is_ok());

    let card = s.find_in_hand_named(P0, "Test Morph").unwrap();
    let face_down = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let down = resolve_top(&cast_from(&s, P0, card, vec![], face_down).unwrap());
    let id = *down
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| down.object(**id).unwrap().face_down)
        .unwrap();
    let turn_up = |life| {
        let payment = Payment {
            alternative: Some(AlternativeCost::Morph),
            ..with_life(life)
        };
        let action = GameAction::turn_face_up(P0, id).payment(payment).build();
        apply(&down, action, &ApplyFlags::NONE)
    };
    assert!(turn_up(1).is_err());
    let up = turn_up(2).unwrap();
    assert_eq!(up.player(P0).life, 16);
    assert!(!up.object(id).unwrap().face_down);
}

/// Rules 601.2f / 107.4f: "each spell that would cost less than three mana
/// to cast costs three mana to cast": a {B} paid with life is still a mana
/// of the cost, a {B/P} paid with life isn't.
#[test]
fn a_black_mana_paid_with_life_counts_toward_what_a_spell_costs() {
    let sphere = CardDefinition::artifact(OracleId::new("test-sphere"), "Sphere", "{3}")
        .with_ability(Ability::Static(StaticAbility::MinimumTotalMana {
            spells: ObjectFilter::spell(),
            mana: 3,
        }));
    let mana_paid = |cost: &str, payment: Payment| {
        let spell = CardDefinition::sorcery(OracleId::new("test-spell"), "Spell", cost)
            .spell(vec![], Effect::gain_life(1));
        let s = Scenario::new()
            .permanent(P0, black_blooded())
            .permanent(P1, sphere.clone())
            .card_in_hand(P0, spell)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let card = s.find_in_hand_named(P0, "Spell").unwrap();
        cast_from(&s, P0, card, vec![], payment)
            .ok()
            .map(|s| 5 - s.player(P0).mana_pool.total())
    };
    assert_eq!(mana_paid("{B}{B}{B}", with_life(3)), Some(0));
    assert_eq!(mana_paid("{B}", with_life(1)), Some(2));
    assert_eq!(mana_paid("{B/P}", with_life(1)), Some(3));
    assert_eq!(mana_paid("{2/B}", with_life(1)), Some(2));
    assert_eq!(mana_paid("{2/B}{2/B}", with_life(1)), Some(2));
}

/// The queries offer the life: how many symbols of the mana cost it may pay
/// for, whether the spell can be cast by it, and the payment found, which
/// uses mana first and names the symbols when it matters.
#[test]
fn queries_offer_life_for_black_mana() {
    let kicked = CardDefinition::sorcery(OracleId::new("test-kicked"), "Kicked", "{R}")
        .with_ability(Ability::kicker("{B}"))
        .spell(vec![], Effect::gain_life(1));
    let mixed = CardDefinition::sorcery(OracleId::new("test-mixed"), "Mixed", "{B}{G/P}")
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .permanent(P0, black_blooded())
        .battlefield(P0, &[SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, kicked)
        .card_in_hand(P0, mixed)
        .mana(P0, ManaType::Red, 1)
        .build();
    let murder = s.find_in_hand(P0, &MURDER).unwrap();
    let info = queries::cast_info(&s, murder, false).unwrap();
    assert_eq!(info.phyrexian, 2);
    assert_eq!(
        info.labels.phyrexian.as_deref(),
        Some("Mana symbols paid with 2 life each")
    );
    assert!(queries::can_cast(&s, murder, false, None));
    let life_paid = |action: GameAction| {
        let auto = queries::auto_payment(&s, &action).unwrap();
        let after = apply(&s, auto.clone(), &ApplyFlags::NONE).unwrap();
        let GameAction::CastSpell { payment, .. } = auto else {
            unreachable!()
        };
        (20 - after.player(P0).life, payment.life_for)
    };
    let cub = Target::Object(bf(&s, P1, &BEAR_CUB));
    // {1}{B}{B}: {R} and the Swamp's {B}, and 2 life.
    let cast = GameAction::cast(P0, murder).targets(vec![cub]).build();
    assert_eq!(life_paid(cast), (2, vec![]));
    // The kicker's {B}, though it's no part of the mana cost: the Swamp, or
    // life without it.
    let kicked = s.find_in_hand_named(P0, "Kicked").unwrap();
    let kick = GameAction::cast(P0, kicked)
        .payment(with_additional(vec![AdditionalCost::Kicker { times: 1 }]))
        .build();
    assert_eq!(
        queries::life_payable_symbols(&s, &kick),
        ManaCost::parse("{B}").unwrap().symbols
    );
    // What a client offers follows the costs chosen, before any target is.
    let offered = |action: &GameAction| queries::life_payable(&s, action).unwrap();
    assert_eq!(offered(&kick).count, 1);
    assert_eq!(offered(&kick).label.as_deref(), Some("Pay 2 life for {B}"));
    let plain = GameAction::cast(P0, kicked).build();
    assert_eq!(offered(&plain).count, 0);
    assert_eq!(offered(&plain).label, None);
    assert_eq!(offered(&GameAction::cast(P0, murder).build()).count, 2);
    // {B}{G/P} with a Swamp: life for the {G/P}, which it names.
    let mixed = s.find_in_hand_named(P0, "Mixed").unwrap();
    let cast = GameAction::cast(P0, mixed).build();
    assert_eq!(
        life_paid(cast),
        (2, ManaCost::parse("{G/P}").unwrap().symbols)
    );
}

/// Rules 118.8 / 601.2f / 107.1a: "as an additional cost to cast this
/// spell, sacrifice half the lands you control, rounded up": exactly that
/// many, the number determined with the total cost, so a land sacrificed for
/// mana afterwards doesn't lower it; none with no lands.
#[test]
fn an_additional_cost_of_a_computed_number_of_permanents() {
    let split = || {
        let lands = ObjectFilter::permanent().with_type(CardType::Land);
        CardDefinition::sorcery(OracleId::new("test-split"), "Test Split", "{0}")
            .with_ability(Ability::AdditionalCost(Cost::sacrifice_permanents(
                lands.clone(),
                Amount::Half {
                    of: Box::new(Amount::Aggregate {
                        over: Objects::Matching(lands.you_control()),
                        what: Aggregate::Count,
                    }),
                    round_up: true,
                },
                vec![],
            )))
            .spell(vec![], Effect::gain_life(1))
    };
    for (lands, half) in [(0, 0), (1, 1), (4, 2), (5, 3)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![FOREST; lands])
            .battlefield(P1, &[FOREST; 3])
            .card_in_hand(P0, split())
            .build();
        let card = s.find_in_hand_named(P0, "Test Split").unwrap();
        let info = mtg_engine::queries::cast_info(&s, card, false).unwrap();
        let [choice] = &info.costs[..] else {
            panic!("{:?}", info.costs)
        };
        assert_eq!((choice.count, choice.max), (half, Some(half)));
        assert_eq!(choice.candidates.len(), lands);
        let mine = s.find_all_on_battlefield(P0, &FOREST);
        let paying = |n: usize| {
            let payment = Payment {
                additional: (mine.iter().take(n))
                    .map(|l| AdditionalCost::Sacrifice(*l))
                    .collect(),
                ..Payment::from_pool()
            };
            cast_from(&s, P0, card, vec![], payment)
        };
        for n in 0..=lands {
            assert_eq!(paying(n).is_ok(), n == half, "{n} of {lands}");
        }
        let after = paying(half).unwrap();
        assert_eq!(
            after.find_all_on_battlefield(P0, &FOREST).len(),
            lands - half
        );
    }
}

/// Rules 602.2b / 118.7b-c: "this ability costs {1}{U} less to activate if
/// [condition]": the blue symbol takes blue mana off, or generic when the
/// cost has no blue left; nothing without the condition.
#[test]
fn an_activation_cost_reduced_by_colored_mana_under_a_condition() {
    let drone = |cost: &str| {
        CardDefinition::artifact(OracleId::new("test-drone"), "Test Drone", "{0}").with_ability(
            Ability::Activated(
                ActivatedAbility::new(
                    vec![Cost::Mana(ManaCost::parse(cost).unwrap())],
                    vec![],
                    Effect::gain_life(1),
                )
                .costing_mana_less_if(
                    "{1}{U}",
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::creature().subtype("Bear").you_control(),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                ),
            ),
        )
    };
    let can = |cost: &str, bear: bool, blue: u32, colorless: u32| {
        let mut sc = Scenario::new()
            .permanent(P0, drone(cost))
            .mana(P0, ManaType::Blue, blue)
            .mana(P0, ManaType::Colorless, colorless);
        if bear {
            sc = sc.battlefield(P0, &[BEAR_CUB]);
        }
        let s = sc.build();
        let id = s.find_on_battlefield_named(P0, "Test Drone").unwrap();
        activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_ok()
    };
    assert!(!can("{2}{U}", false, 1, 1), "no Bear: the whole cost");
    assert!(can("{2}{U}", false, 1, 2));
    assert!(can("{2}{U}", true, 0, 1), "{{1}} left, no blue");
    assert!(!can("{2}{U}", true, 0, 0));
    assert!(can("{4}", true, 0, 2), "{{U}} off the generic mana");
    assert!(!can("{4}", true, 0, 1));
    assert!(can("{U}{U}", true, 1, 0), "{{1}} has no generic to reduce");
    assert!(!can("{U}{U}", true, 0, 2), "a blue symbol stays blue");
}
