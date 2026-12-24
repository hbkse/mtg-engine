//! Strixhaven: School of Mages (STX): colorless cards (artifacts and lands).

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn named_counter(s: &GameState, id: ObjectId, name: &str) -> i32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(name.into())) as i32
}

/// The index of the permanent's first mana ability.
fn mana_index(s: &GameState, id: ObjectId) -> usize {
    s.abilities_of(id)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .expect("a mana ability")
}

// ----- Biblioplex Assistant --------------------------------------------------------------

/// Biblioplex Assistant: puts up to one instant or sorcery card from your graveyard on top.
#[test]
fn biblioplex_assistant_puts_an_instant_or_sorcery_on_top_of_the_library() {
    let s = Scenario::new()
        .hand(P0, &[BIBLIOPLEX_ASSISTANT])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIBLIOPLEX_ASSISTANT,
        vec![],
        Payment::from_pool(),
    ));
    let assistant = s.find_on_battlefield(P0, &BIBLIOPLEX_ASSISTANT).unwrap();
    assert!(s.has_keyword(assistant, Keyword::Flying));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an instant or sorcery card"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(opt)]);
    let s = resolve_top(&s);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(OPT));
    assert_eq!(s.player(P0).library.len(), 3);
}

// ----- Codie, Vociferous Codex -----------------------------------------------------------

/// Codie: you can't cast permanent spells, but can cast instants and sorceries.
#[test]
fn codie_vociferous_codex_stops_permanent_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[CODIE_VOCIFEROUS_CODEX])
        .hand(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .hand(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Codie: {4}, {T}: Add {W}{U}{B}{R}{G}; the next spell cast this turn exiles cards until an
/// instant or sorcery with lesser mana value, which may be cast free this turn; the other
/// exiled cards go to the bottom.
#[test]
fn codie_vociferous_codex_casts_a_cheaper_spell_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[CODIE_VOCIFEROUS_CODEX])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, SERRA_ANGEL, LIGHTNING_BOLT, ISLAND, SWAMP])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let codie = s.find_on_battlefield(P0, &CODIE_VOCIFEROUS_CODEX).unwrap();
    let index = mana_index(&s, codie);
    let s = activate(&s, P0, codie, index, vec![], Payment::from_pool()).unwrap();
    for color in [
        ManaType::White,
        ManaType::Blue,
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ] {
        assert_eq!(s.player(P0).mana_pool.get(color), 1, "{color:?}");
    }
    // Divination has mana value 3: the Bolt (1) is the card to cast.
    let s = cast(&s, P0, &DIVINATION, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(!s.stack.is_empty());
    let s = resolve_top(&s);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    assert_eq!(s.exile.len(), 1, "the other cards went to the bottom");
    let s = act(
        &s,
        GameAction::cast(P0, bolt)
            .targets(vec![Target::Player(P1)])
            .payment(free())
            .build(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

// ----- Cogwork Archivist -----------------------------------------------------------------

/// Cogwork Archivist: puts target card from a graveyard on the bottom of its owner's library.
#[test]
fn cogwork_archivist_puts_a_card_on_the_bottom_of_its_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[COGWORK_ARCHIVIST])
        .graveyard(P1, &[BEAR_CUB])
        .library(P1, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let archivist = s.find_on_battlefield(P0, &COGWORK_ARCHIVIST).unwrap();
    assert!(s.has_keyword(archivist, Keyword::Reach));
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, archivist, "bottom of its owner's library");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archivist,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    let bottom = *s.player(P1).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.oracle_id, Some(BEAR_CUB));
}

// ----- Excavated Wall --------------------------------------------------------------------

/// Excavated Wall: a 0/4 defender that mills a card.
#[test]
fn excavated_wall_mills_a_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EXCAVATED_WALL])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &EXCAVATED_WALL).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let index = ability_index(&s, wall, "Mill a card");
    let s = resolve_top(&activate(&s, P0, wall, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Letter of Acceptance --------------------------------------------------------------

/// Letter of Acceptance: any color of mana; or {2}, {T}, sacrifice it to draw a card.
#[test]
fn letter_of_acceptance_taps_for_mana_or_sacrifices_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[LETTER_OF_ACCEPTANCE])
        .build();
    let letter = s.find_on_battlefield(P0, &LETTER_OF_ACCEPTANCE).unwrap();
    let green = activate_for_mana(&s, P0, letter, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    let s = Scenario::new()
        .battlefield(P0, &[LETTER_OF_ACCEPTANCE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let letter = s.find_on_battlefield(P0, &LETTER_OF_ACCEPTANCE).unwrap();
    let index = ability_index(&s, letter, "Draw a card");
    let s = resolve_top(&activate(&s, P0, letter, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &LETTER_OF_ACCEPTANCE).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Reflective Golem ------------------------------------------------------------------

fn golem_pump(pay: Option<bool>, retarget_cub: bool) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[REFLECTIVE_GOLEM, BEAR_CUB])
        .hand(P0, &[BIG_PLAY])
        .mana(P0, ManaType::Green, 4)
        .build();
    let golem = s.find_on_battlefield(P0, &REFLECTIVE_GOLEM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let target = if pay.is_some() { golem } else { cub };
    let mut s = cast(
        &s,
        P0,
        &BIG_PLAY,
        vec![Target::Object(target)],
        Payment::from_pool(),
    );
    for _ in 0..6 {
        s = match (&s.pending, pay) {
            (None, _) if s.stack.is_empty() => return s,
            (None, _) => resolve_top(&s),
            (
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }),
                Some(true),
            ) => pay_golem(&s, Some(Payment::from_pool())),
            (
                Some(Decision::EffectChoice {
                    choice: EffectChoice::PayCost { .. },
                    ..
                }),
                _,
            ) => pay_golem(&s, None),
            (
                Some(Decision::EffectChoice {
                    choice: EffectChoice::NewTargets { .. },
                    ..
                }),
                _,
            ) => {
                // "You may choose new targets for the copy."
                let new = if retarget_cub { cub } else { golem };
                choose_targets(&s, P0, vec![Target::Object(new)])
            }
            (Some(other), _) => panic!("unexpected {other:?}"),
        };
    }
    s
}

fn pay_golem(s: &GameState, payment: Option<Payment>) -> GameState {
    pay(s, P0, payment)
}

/// Reflective Golem: when a spell you cast targets only it, you may pay {2} to copy the spell.
#[test]
fn reflective_golem_copies_a_spell_that_targets_only_it() {
    let s = golem_pump(Some(true), false);
    let golem = s.find_on_battlefield(P0, &REFLECTIVE_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(8), Some(9)));
    let s = golem_pump(Some(false), false);
    let golem = s.find_on_battlefield(P0, &REFLECTIVE_GOLEM).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(5), Some(6)));
}

/// Reflective Golem: the copy may be given a new target.
#[test]
fn reflective_golem_copy_may_choose_a_new_target() {
    let s = golem_pump(Some(true), true);
    let golem = s.find_on_battlefield(P0, &REFLECTIVE_GOLEM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(golem), s.toughness(golem)), (Some(5), Some(6)));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(5), Some(5)));
}

/// Reflective Golem: a spell that targets another creature doesn't trigger it.
#[test]
fn reflective_golem_ignores_spells_that_target_other_creatures() {
    let s = golem_pump(None, false);
    assert!(s.pending.is_none());
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(cub), Some(5));
}

// ----- Strixhaven Stadium ----------------------------------------------------------------

/// Strixhaven Stadium: taps for {C} and a point counter.
#[test]
fn strixhaven_stadium_taps_for_colorless_and_a_point_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[STRIXHAVEN_STADIUM])
        .build();
    let stadium = s.find_on_battlefield(P0, &STRIXHAVEN_STADIUM).unwrap();
    let index = mana_index(&s, stadium);
    let s = activate(&s, P0, stadium, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    assert_eq!(named_counter(&s, stadium, "point"), 1);
}

/// Strixhaven Stadium: your creature hitting an opponent adds a point counter; the tenth wins
/// you the game; a creature hitting you removes one.
#[test]
fn strixhaven_stadium_counts_points_for_combat_damage() {
    let build = |points: u32, mine: bool| {
        let sc = Scenario::new()
            .battlefield(P0, &[STRIXHAVEN_STADIUM, GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .counters(
                P0,
                &STRIXHAVEN_STADIUM,
                CounterKind::Named("point".into()),
                points,
            )
            .unknown_library(P0, 3)
            .unknown_library(P1, 3);
        if mine {
            sc.build()
        } else {
            sc.active_player(P1).build()
        }
    };
    // Nine points and a hit: ten, the opponent loses.
    let s = build(9, true);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    assert!(!s.player(P1).in_game());
    // Eight points and a hit: nine, the game goes on.
    let s = build(8, true);
    let stadium = s.find_on_battlefield(P0, &STRIXHAVEN_STADIUM).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&hit_unblocked(&s, bears));
    assert!(s.player(P1).in_game());
    assert_eq!(named_counter(&s, stadium, "point"), 9);
    // Their creature hits you: one point fewer.
    let s = build(5, false);
    let stadium = s.find_on_battlefield(P0, &STRIXHAVEN_STADIUM).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_top(&s);
    assert_eq!(named_counter(&s, stadium, "point"), 4);
}

// ----- Team Pennant ----------------------------------------------------------------------

/// Team Pennant: +1/+1, vigilance and trample; equip creature token {1}, equip {3}.
#[test]
fn team_pennant_equips_tokens_cheaply() {
    let inkling = cards::token(&cards::token_ids::INKLING_2_1_WHITE_BLACK).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[TEAM_PENNANT, BEAR_CUB])
        .permanent(P0, inkling)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let pennant = s.find_on_battlefield(P0, &TEAM_PENNANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let token = s.find_on_battlefield_named(P0, "Inkling Token").unwrap();
    let index = s
        .abilities_of(pennant)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap();
    assert!(
        activate(
            &s,
            P0,
            pennant,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature token only"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pennant,
            index,
            vec![Target::Object(token)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(2)));
    assert!(s.has_keyword(token, Keyword::Vigilance));
    assert!(s.has_keyword(token, Keyword::Trample));
}

/// Team Pennant: equip {3} for any creature.
#[test]
fn team_pennant_equips_any_creature_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[TEAM_PENNANT, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let pennant = s.find_on_battlefield(P0, &TEAM_PENNANT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, pennant, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pennant,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
}

// ----- Zephyr Boots ----------------------------------------------------------------------

/// Zephyr Boots: flying, and loot when the equipped creature hits a player.
#[test]
fn zephyr_boots_gives_flying_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEPHYR_BOOTS, BEAR_CUB])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let boots = s.find_on_battlefield(P0, &ZEPHYR_BOOTS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, boots, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            boots,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::Flying));
    let s = hit_unblocked(&s, cub);
    let s = resolve_top(&s);
    // Draw the Island, then discard a card (two in hand).
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

// ----- Access Tunnel ---------------------------------------------------------------------

/// Access Tunnel: makes a creature with power 3 or less unblockable this turn.
#[test]
fn access_tunnel_makes_a_small_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[ACCESS_TUNNEL, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .step(Step::PrecombatMain)
        .build();
    let tunnel = s.find_on_battlefield(P0, &ACCESS_TUNNEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, tunnel, "can't be blocked");
    assert!(
        activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "power 4"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tunnel,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: cub
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Archway Commons -------------------------------------------------------------------

/// Archway Commons: enters tapped; sacrificed unless you pay {1}.
#[test]
fn archway_commons_is_sacrificed_unless_you_pay() {
    for paid in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[ARCHWAY_COMMONS])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let s = play_land(&s, P0, &ARCHWAY_COMMONS);
        let land = s.find_on_battlefield(P0, &ARCHWAY_COMMONS).unwrap();
        assert!(s.object(land).unwrap().tapped);
        let s = resolve_top(&s);
        let s = pay(
            &s,
            P0,
            if paid {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        assert_eq!(s.find_on_battlefield(P0, &ARCHWAY_COMMONS).is_some(), paid);
        assert_eq!(s.find_in_graveyard(P0, &ARCHWAY_COMMONS).is_some(), !paid);
    }
}

// ----- The Biblioplex --------------------------------------------------------------------

fn biblioplex(hand: &[OracleId], top: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, &[THE_BIBLIOPLEX])
        .hand(P0, hand)
        .library(P0, top)
        .mana(P0, ManaType::Colorless, 2)
        .build()
}

/// The Biblioplex: usable only with exactly zero or seven cards in hand.
#[test]
fn the_biblioplex_needs_zero_or_seven_cards_in_hand() {
    for (count, ok) in [
        (0usize, true),
        (1, false),
        (6, false),
        (7, true),
        (8, false),
    ] {
        let hand: Vec<OracleId> = std::iter::repeat_n(ISLAND, count).collect();
        let s = biblioplex(&hand, &[OPT]);
        let land = s.find_on_battlefield(P0, &THE_BIBLIOPLEX).unwrap();
        let index = ability_index(&s, land, "Look at the top card");
        assert_eq!(
            activate(&s, P0, land, index, vec![], Payment::from_pool()).is_ok(),
            ok,
            "{count} cards"
        );
    }
}

/// The Biblioplex: an instant or sorcery on top may go to your hand; otherwise you may put
/// the top card into your graveyard.
#[test]
fn the_biblioplex_takes_instants_and_may_bin_the_rest() {
    let activate_it = |s: &GameState| {
        let land = s.find_on_battlefield(P0, &THE_BIBLIOPLEX).unwrap();
        let index = ability_index(s, land, "Look at the top card");
        resolve_top(&activate(s, P0, land, index, vec![], Payment::from_pool()).unwrap())
    };
    // An instant on top: into your hand.
    let s = biblioplex(&[], &[OPT, ISLAND]);
    let s = activate_it(&s);
    let opt = find_in_library(&s, P0, &OPT).unwrap();
    let s = choose(&s, P0, vec![opt]);
    assert!(s.find_in_hand(P0, &OPT).is_some());
    assert!(s.pending.is_none(), "no graveyard question after taking it");
    // Declining it: you may put it into the graveyard.
    let s = biblioplex(&[], &[OPT, ISLAND]);
    let s = activate_it(&s);
    let s = choose(&s, P0, vec![]);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &OPT).is_some());
    // A land on top: nothing to take, but you may put it into the graveyard (or not).
    let s = biblioplex(&[], &[FOREST, ISLAND]);
    let s = activate_it(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = biblioplex(&[], &[FOREST, ISLAND]);
    let s = activate_it(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &FOREST).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Hall of Oracles -------------------------------------------------------------------

/// Hall of Oracles: {C}; {1},{T} for any color; a counter at sorcery speed after casting an
/// instant or sorcery this turn.
#[test]
fn hall_of_oracles_adds_counters_after_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_ORACLES, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hall = s.find_on_battlefield(P0, &HALL_OF_ORACLES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, hall, "Put a +1/+1 counter");
    assert!(
        activate(
            &s,
            P0,
            hall,
            index,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err(),
        "no instant or sorcery cast yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            hall,
            index,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Hall of Oracles: taps for {C}, or {1}, {T} for one mana of any color.
#[test]
fn hall_of_oracles_makes_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_ORACLES])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let hall = s.find_on_battlefield(P0, &HALL_OF_ORACLES).unwrap();
    let plain = activate(&s, P0, hall, 0, vec![], Payment::default()).unwrap();
    assert_eq!(plain.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let colored = activate_for_mana(&s, P0, hall, 1, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(colored.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- The Campuses ----------------------------------------------------------------------

/// The Campuses: enter tapped, tap for either of two colors, {4}, {T}: scry 1.
#[test]
fn campuses_tap_for_two_colors_and_scry() {
    for (card, colors) in [
        (LOREHOLD_CAMPUS, [ManaType::Red, ManaType::White]),
        (PRISMARI_CAMPUS, [ManaType::Blue, ManaType::Red]),
        (QUANDRIX_CAMPUS, [ManaType::Green, ManaType::Blue]),
        (SILVERQUILL_CAMPUS, [ManaType::White, ManaType::Black]),
        (WITHERBLOOM_CAMPUS, [ManaType::Black, ManaType::Green]),
    ] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .build();
        let s = play_land(&s, P0, &card);
        let land = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.object(land).unwrap().tapped);
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Colorless, 4)
            .build();
        let land = s.find_on_battlefield(P0, &card).unwrap();
        for color in colors {
            let tapped = activate_for_mana(&s, P0, land, 1, Payment::default(), color)
                .unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(tapped.player(P0).mana_pool.get(color), 1);
        }
        let index = ability_index(&s, land, "Scry 1");
        let scried =
            resolve_top(&activate(&s, P0, land, index, vec![], Payment::from_pool()).unwrap());
        let scried = keep_all(&scried);
        assert!(scried.pending.is_none());
    }
}

// ----- Spell Satchel ---------------------------------------------------------------------

/// Spell Satchel: magecraft book counters; remove one for {C}.
#[test]
fn spell_satchel_collects_book_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[SPELL_SATCHEL])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let satchel = s.find_on_battlefield(P0, &SPELL_SATCHEL).unwrap();
    // A creature spell isn't magecraft.
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert_eq!(named_counter(&s, satchel, "book"), 0);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(named_counter(&s, satchel, "book"), 1);
    let index = mana_index(&s, satchel);
    let s = activate(&s, P0, satchel, index, vec![], Payment::default()).unwrap();
    assert_eq!(named_counter(&s, satchel, "book"), 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 1);
    // With no counter left, it can't be activated.
    assert!(activate(&s, P0, satchel, index, vec![], Payment::default()).is_err());
}

/// Spell Satchel: three counters and {3} draw a card.
#[test]
fn spell_satchel_draws_for_three_counters() {
    let build = |counters: u32| {
        Scenario::new()
            .battlefield(P0, &[SPELL_SATCHEL])
            .counters(
                P0,
                &SPELL_SATCHEL,
                CounterKind::Named("book".into()),
                counters,
            )
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(2);
    let satchel = s.find_on_battlefield(P0, &SPELL_SATCHEL).unwrap();
    let index = ability_index(&s, satchel, "Draw a card");
    assert!(activate(&s, P0, satchel, index, vec![], Payment::from_pool()).is_err());
    let s = build(3);
    let satchel = s.find_on_battlefield(P0, &SPELL_SATCHEL).unwrap();
    let s = resolve_top(&activate(&s, P0, satchel, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(named_counter(&s, satchel, "book"), 0);
}
