//! Behaviour tests for the colorless Wilds of Eldraine (WOE) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn activated_index(s: &GameState, source: ObjectId) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .expect("no activated ability")
}

/// Syr Ginger: "Whenever another artifact you control is put into a
/// graveyard from the battlefield, put a +1/+1 counter on Syr Ginger and
/// scry 1."
#[test]
fn syr_ginger_grows_and_scries_when_another_artifact_goes_to_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER, FOUNTAINPORT_BELL])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    let bell = s.find_on_battlefield(P0, &FOUNTAINPORT_BELL).unwrap();
    let index = activated_index(&s, bell);
    let s = activate(&s, P0, bell, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2, "the Bell's draw and Ginger's trigger");
    let s = keep_all(&resolve_top(&s));
    assert_eq!((s.power(ginger), s.toughness(ginger)), (Some(4), Some(2)));
}

/// A token artifact is put into the graveyard too (rule 111.7), so
/// sacrificing a Treasure for mana triggers Syr Ginger.
#[test]
fn syr_ginger_triggers_on_a_sacrificed_treasure() {
    let treasure = cards::token(&cards::token_ids::TREASURE).unwrap();
    let s = Scenario::new()
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .permanent(P0, treasure)
        .library(P0, &[ISLAND])
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let s = activate_for_mana(&s, P0, treasure, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.stack.len(), 1, "Ginger's trigger");
    let s = keep_all(&resolve_top(&s));
    assert_eq!(s.power(ginger), Some(4));
}

/// Itself going to the graveyard isn't "another artifact", and neither is
/// an opponent's artifact.
#[test]
fn syr_ginger_ignores_opponents_artifacts() {
    let s = Scenario::new()
        .mana(P1, ManaType::Colorless, 1)
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .battlefield(P1, &[FOUNTAINPORT_BELL])
        .library(P1, &[ISLAND])
        .active_player(P1)
        .build();
    let bell = s.find_on_battlefield(P1, &FOUNTAINPORT_BELL).unwrap();
    let index = activated_index(&s, bell);
    let s = activate(&s, P1, bell, index, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "only the Bell's draw");
}

/// "Syr Ginger has trample, hexproof, and haste as long as an opponent
/// controls a planeswalker."
#[test]
fn syr_ginger_has_keywords_while_an_opponent_controls_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    for k in [Keyword::Trample, Keyword::Hexproof, Keyword::Haste] {
        assert!(!s.has_keyword(ginger, k), "no planeswalker: no {k:?}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .permanent(P1, test_jace())
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    for k in [Keyword::Trample, Keyword::Hexproof, Keyword::Haste] {
        assert!(s.has_keyword(ginger, k), "{k:?}");
    }
    let s = Scenario::new()
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .permanent(P0, test_jace())
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    assert!(
        !s.has_keyword(ginger, Keyword::Hexproof),
        "your own planeswalker doesn't count"
    );
}

/// "{2}, {T}, Sacrifice Syr Ginger: You gain life equal to its power."
/// Its power as it last existed, counters included.
#[test]
fn syr_ginger_sacrifices_for_life_equal_to_its_power() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[SYR_GINGER_THE_MEAL_ENDER])
        .counters(
            P0,
            &SYR_GINGER_THE_MEAL_ENDER,
            CounterKind::PlusOnePlusOne,
            2,
        )
        .build();
    let ginger = s
        .find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
        .unwrap();
    let index = activated_index(&s, ginger);
    let s = activate(&s, P0, ginger, index, vec![], Payment::from_pool()).unwrap();
    assert!(
        s.find_on_battlefield(P0, &SYR_GINGER_THE_MEAL_ENDER)
            .is_none()
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 25);
}

/// Agatha's Soul Cauldron: "{T}: Exile target card from a graveyard. When a
/// creature card is exiled this way, put a +1/+1 counter on target creature
/// you control." Then "Creatures you control with +1/+1 counters on them
/// have all activated abilities of all creature cards exiled with Agatha's
/// Soul Cauldron." and "You may spend mana as though it were mana of any
/// color to activate abilities of creatures you control."
#[test]
fn agathas_soul_cauldron_shares_exiled_creatures_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[AGATHAS_SOUL_CAULDRON, BEAR_CUB, GRIZZLY_BEARS])
        .graveyard(P1, &[SHIVAN_DRAGON, SHOCK])
        .build();
    let cauldron = s.find_on_battlefield(P0, &AGATHAS_SOUL_CAULDRON).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dragon = s.find_in_graveyard(P1, &SHIVAN_DRAGON).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let exile = ability_index(&s, cauldron, "Exile target card");

    // A noncreature card: no reflexive trigger.
    let s1 = resolve_top(
        &activate(
            &s,
            P0,
            cauldron,
            exile,
            vec![Target::Object(shock)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s1.pending.is_none() && s1.stack.is_empty());

    let s = resolve_top(
        &activate(
            &s,
            P0,
            cauldron,
            exile,
            vec![Target::Object(dragon)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );

    // The Bear Cub has the Dragon's "{R}: This creature gets +1/+0", paid
    // with green mana; the Grizzly Bears, without a counter, doesn't.
    let pump = ability_index(&s, cub, "+1/+0");
    assert!(
        s.abilities_of(bears)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
    let s = Scenario::new().mana(P0, ManaType::Green, 1).add_to(&s);
    let s = resolve_top(&activate(&s, P0, cub, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(cub), Some(4));
}

/// Three Bowls of Porridge: "{2}, {T}: Choose one that hasn't been chosen
/// — • This artifact deals 2 damage to target creature. • Tap target
/// creature. • Sacrifice this artifact. You gain 3 life." Each mode once,
/// over several turns.
#[test]
fn three_bowls_of_porridge_chooses_each_mode_once() {
    let s = Scenario::new()
        .battlefield(P0, &[THREE_BOWLS_OF_PORRIDGE])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bowls = s.find_on_battlefield(P0, &THREE_BOWLS_OF_PORRIDGE).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let with_mana = |s: &GameState| Scenario::new().mana(P0, ManaType::Colorless, 2).add_to(s);
    let activate_mode = |s: &GameState, mode: usize, targets: Vec<Target>| {
        apply(
            &with_mana(s),
            GameAction::activate(P0, bowls, 0)
                .mode(mode)
                .targets(targets)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let next_turn = |s: &GameState| {
        let turn = s.turn.number + 2;
        advance_until(s, move |s| {
            s.turn.number == turn && s.turn.step == Step::PrecombatMain && s.priority.is_some()
        })
    };

    let s = resolve_top(&activate_mode(&s, 0, vec![Target::Object(bears)]).unwrap());
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "2 damage"
    );

    let s = next_turn(&s);
    assert!(
        activate_mode(&s, 0, vec![Target::Object(giant)]).is_err(),
        "already chosen"
    );
    let s = resolve_top(&activate_mode(&s, 1, vec![Target::Object(giant)]).unwrap());
    assert!(s.object(giant).unwrap().tapped);

    let s = next_turn(&s);
    let s = resolve_top(&activate_mode(&s, 2, vec![]).unwrap());
    assert!(
        s.find_on_battlefield(P0, &THREE_BOWLS_OF_PORRIDGE)
            .is_none()
    );
    assert_eq!(s.player(P0).life, 23);
}

// ----- Artifacts --------------------------------------------------------------

fn permanents_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn mana_ability_indexes(s: &GameState, id: ObjectId) -> Vec<usize> {
    s.abilities_of(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .collect()
}

fn attack_to_blockers(s: &GameState, attackers: &[ObjectId]) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, attackers, P1)
}

/// Candy Trail: "When this artifact enters, scry 2. {2}, {T}, Sacrifice this
/// artifact: You gain 3 life and draw a card." It's a Food and a Clue.
#[test]
fn candy_trail_scries_then_sacrifices_for_life_and_a_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .hand(P0, &[CANDY_TRAIL])
        .library(P0, &[ISLAND, PLAINS, FOREST])
        .build();
    let s = cast(&s, P0, &CANDY_TRAIL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "scry 2");
    let s = keep_all(&s);
    let trail = s.find_on_battlefield(P0, &CANDY_TRAIL).unwrap();
    let chars = s.characteristics(trail).unwrap();
    assert!(chars.has_subtype("Food") && chars.has_subtype("Clue"));
    let index = ability_index(&s, trail, "gain 3 life and draw");
    let s = resolve_top(&activate(&s, P0, trail, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &CANDY_TRAIL).is_none());
}

/// Collector's Vault: "{2}, {T}: Draw a card, then discard a card. Create a
/// Treasure token."
#[test]
fn collectors_vault_loots_and_makes_a_treasure() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[COLLECTORS_VAULT])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND])
        .build();
    let vault = s.find_on_battlefield(P0, &COLLECTORS_VAULT).unwrap();
    let index = ability_index(&s, vault, "Draw a card");
    let s = resolve_top(&activate(&s, P0, vault, index, vec![], Payment::from_pool()).unwrap());
    // Two cards in hand: choose the Plains to discard.
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &PLAINS).is_some());
    assert_eq!(permanents_named(&s, P0, "Treasure Token").len(), 1);
}

/// Eriette's Tempting Apple: "When Eriette's Tempting Apple enters, gain
/// control of target creature until end of turn. Untap that creature. It
/// gains haste until end of turn. {2}, {T}, Sacrifice Eriette's Tempting
/// Apple: You gain 3 life. {2}, {T}, Sacrifice Eriette's Tempting Apple:
/// Target opponent loses 3 life."
#[test]
fn eriettes_tempting_apple_steals_a_creature_when_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 4)
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .hand(P0, &[ERIETTES_TEMPTING_APPLE])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ERIETTES_TEMPTING_APPLE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(angel)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(s.object(angel).unwrap().controller, P0);
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
}

#[test]
fn eriettes_tempting_apple_sacrifices_for_life_or_to_drain() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Colorless, 2)
            .battlefield(P0, &[ERIETTES_TEMPTING_APPLE])
            .build()
    };
    let s = setup();
    let apple = s.find_on_battlefield(P0, &ERIETTES_TEMPTING_APPLE).unwrap();
    let life = ability_index(&s, apple, "You gain 3 life");
    let drain = ability_index(&s, apple, "loses 3 life");
    let gained = resolve_top(&activate(&s, P0, apple, life, vec![], Payment::from_pool()).unwrap());
    assert_eq!(gained.player(P0).life, 23);
    assert!(
        gained
            .find_on_battlefield(P0, &ERIETTES_TEMPTING_APPLE)
            .is_none()
    );
    let drained = resolve_top(
        &activate(
            &s,
            P0,
            apple,
            drain,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(drained.player(P1).life, 17);
    // Target opponent: not yourself.
    assert!(
        activate(
            &s,
            P0,
            apple,
            drain,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Gingerbrute: "Haste. {1}: This creature can't be blocked this turn except
/// by creatures with haste. {2}, {T}, Sacrifice this creature: You gain 3
/// life."
#[test]
fn gingerbrute_is_blocked_only_by_hasty_creatures_once_activated() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[GINGERBRUTE])
        .battlefield(P1, &[GRIZZLY_BEARS, HARRIED_SPEARGUARD])
        .build();
    let guard = s.find_on_battlefield(P1, &HARRIED_SPEARGUARD).unwrap();
    let brute = s.find_on_battlefield(P0, &GINGERBRUTE).unwrap();
    assert!(s.has_keyword(brute, Keyword::Haste));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, brute, "except by creatures with haste");
    let s = resolve_top(&activate(&s, P0, brute, index, vec![], Payment::from_pool()).unwrap());
    let s = attack_to_blockers(&s, &[brute]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: brute
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature without haste can't block it"
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: guard,
                    attacker: brute
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "a creature with haste can"
    );
}

#[test]
fn gingerbrute_sacrifices_for_three_life() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[GINGERBRUTE])
        .build();
    let brute = s.find_on_battlefield(P0, &GINGERBRUTE).unwrap();
    let index = ability_index(&s, brute, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, brute, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &GINGERBRUTE).is_none());
}

/// Hylda's Crown of Winter: "{1}, {T}: Tap target creature. This ability
/// costs {1} less to activate during your turn. {3}, Sacrifice Hylda's Crown
/// of Winter: Draw a card for each tapped creature your opponents control."
#[test]
fn hyldas_crown_taps_a_creature_for_less_on_your_turn() {
    let setup = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[HYLDAS_CROWN_OF_WINTER])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    // Your turn: free.
    let s = setup(P0);
    let crown = s.find_on_battlefield(P0, &HYLDAS_CROWN_OF_WINTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, crown, "Tap target creature");
    let s0 = resolve_top(
        &activate(
            &s,
            P0,
            crown,
            index,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s0.object(bears).unwrap().tapped);
    // On the opponent's turn it costs {1}.
    let s = setup(P1);
    let crown = s.find_on_battlefield(P0, &HYLDAS_CROWN_OF_WINTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &s,
            P0,
            crown,
            index,
            vec![Target::Object(bears)],
            Payment::default()
        )
        .is_err()
    );
}

#[test]
fn hyldas_crown_draws_for_each_tapped_opposing_creature() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[HYLDAS_CROWN_OF_WINTER, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .build();
    let crown = s.find_on_battlefield(P0, &HYLDAS_CROWN_OF_WINTER).unwrap();
    let index = ability_index(&s, crown, "Draw a card for each");
    let s = resolve_top(&activate(&s, P0, crown, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// The Irencrag: "{T}: Add {C}. Whenever a legendary creature you control
/// enters, you may have The Irencrag become a legendary Equipment artifact
/// named Everflame, Heroes' Legacy. If you do, it gains equip {3} and
/// 'Equipped creature gets +3/+3' and loses all other abilities."
#[test]
fn the_irencrag_taps_for_colorless_and_may_become_everflame() {
    let setup = || {
        Scenario::new()
            .mana(P0, ManaType::Red, 6)
            .mana(P0, ManaType::Green, 2)
            .battlefield(P0, &[THE_IRENCRAG, GRIZZLY_BEARS])
            .hand(P0, &[GODDRIC_CLOAKED_REVELER, GRIZZLY_BEARS])
            .build()
    };
    let s = setup();
    let crag = s.find_on_battlefield(P0, &THE_IRENCRAG).unwrap();
    let tap = mana_ability_indexes(&s, crag)[0];
    let tapped = activate(&s, P0, crag, tap, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);

    // A nonlegendary creature doesn't trigger it.
    let plain = resolve_all(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(plain.pending.is_none());
    // A legendary creature does; declining changes nothing.
    let entered = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GODDRIC_CLOAKED_REVELER,
        vec![],
        Payment::from_pool(),
    )));
    let declined = resolve_all(&option(&entered, P0, 0));
    assert_eq!(declined.object(crag).unwrap().card.name, "The Irencrag");
    assert!(
        !declined
            .characteristics(crag)
            .unwrap()
            .has_subtype("Equipment")
    );
    // Accepting: Everflame, an Equipment with equip {3} and +3/+3.
    let s = resolve_all(&option(&entered, P0, 1));
    let chars = s.characteristics(crag).unwrap();
    assert_eq!(chars.name, "Everflame, Heroes' Legacy");
    assert!(chars.has_subtype("Equipment"));
    assert!(
        mana_ability_indexes(&s, crag).is_empty(),
        "loses the mana ability"
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let equip = ability_index(&s, crag, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            crag,
            equip,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(crag).unwrap().attached_to, Some(bears));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
}

/// Scarecrow Guide: "Reach. {1}: Add one mana of any color. Activate only
/// once each turn."
#[test]
fn scarecrow_guide_makes_one_mana_of_any_color_once_each_turn() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 2)
        .battlefield(P0, &[SCARECROW_GUIDE])
        .build();
    let guide = s.find_on_battlefield(P0, &SCARECROW_GUIDE).unwrap();
    assert!(s.has_keyword(guide, Keyword::Reach));
    let index = mana_ability_indexes(&s, guide)[0];
    let first = apply(
        &s,
        GameAction::activate(P0, guide, index)
            .mana_choice(ManaType::Blue)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(first.player(P0).mana_pool.get(ManaType::Blue), 1);
    let second = apply(
        &first,
        GameAction::activate(P0, guide, index)
            .mana_choice(ManaType::Red)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(second.is_err(), "once each turn");
}

// ----- Lands ------------------------------------------------------------------

/// Crystal Grotto: "When this land enters, scry 1. {T}: Add {C}. {1}, {T}:
/// Add one mana of any color."
#[test]
fn crystal_grotto_scries_and_makes_colorless_or_any_color() {
    let s = Scenario::new()
        .hand(P0, &[CRYSTAL_GROTTO])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let s = play_land(&s, P0, &CRYSTAL_GROTTO);
    let s = resolve_top(&s);
    assert!(s.pending.is_some(), "scry 1");
    let s = keep_all(&s);
    let grotto = s.find_on_battlefield(P0, &CRYSTAL_GROTTO).unwrap();
    let abilities = mana_ability_indexes(&s, grotto);
    assert_eq!(abilities.len(), 2);
    let tapped = activate(&s, P0, grotto, abilities[0], vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

#[test]
fn crystal_grotto_filters_one_mana_into_any_color() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 1)
        .battlefield(P0, &[CRYSTAL_GROTTO])
        .build();
    let grotto = s.find_on_battlefield(P0, &CRYSTAL_GROTTO).unwrap();
    let index = mana_ability_indexes(&s, grotto)[1];
    let s = apply(
        &s,
        GameAction::activate(P0, grotto, index)
            .mana_choice(ManaType::Green)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

/// Edgewall Inn: "This land enters tapped. As this land enters, choose a
/// color. {T}: Add one mana of the chosen color. {3}, {T}, Sacrifice this
/// land: Return target card that has an Adventure from your graveyard to your
/// hand."
#[test]
fn edgewall_inn_enters_tapped_and_makes_the_chosen_color() {
    let mut g = Game::from(
        Scenario::new()
            .hand(P0, &[EDGEWALL_INN])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5),
    );
    g.play_land(P0, &EDGEWALL_INN);
    g.act(GameAction::ChooseOption {
        player: P0,
        option: 3,
    });
    let inn = g.bf(P0, &EDGEWALL_INN);
    assert!(g.s.object(inn).unwrap().tapped, "enters tapped");
    // Two turns later it untaps and taps for the chosen color (red).
    g.advance_to(3, Step::PrecombatMain);
    let index = mana_ability_indexes(&g.s, inn)[0];
    let s = activate(&g.s, P0, inn, index, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn edgewall_inn_returns_an_adventure_card_from_the_graveyard() {
    let s = Scenario::new()
        .mana(P0, ManaType::Colorless, 3)
        .battlefield(P0, &[EDGEWALL_INN])
        .graveyard(P0, &[BEANSTALK_WURM_PLANT_BEANS, GRIZZLY_BEARS])
        .build();
    let inn = s.find_on_battlefield(P0, &EDGEWALL_INN).unwrap();
    let wurm = s
        .find_in_graveyard(P0, &BEANSTALK_WURM_PLANT_BEANS)
        .unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let index = ability_index(&s, inn, "Adventure");
    assert!(
        activate(
            &s,
            P0,
            inn,
            index,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            inn,
            index,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &BEANSTALK_WURM_PLANT_BEANS).is_some());
    assert!(s.find_on_battlefield(P0, &EDGEWALL_INN).is_none());
}

/// A Restless land from the main phase: P0 animates it, then attacks with it.
fn animate_and_attack(
    s: &GameState,
    land: ObjectId,
    fragment: &str,
    payment: Payment,
) -> GameState {
    let index = ability_index(s, land, fragment);
    let s = resolve_top(&activate(s, P0, land, index, vec![], payment).unwrap());
    attack_to_blockers(&s, &[land])
}

/// Restless Bivouac: "This land enters tapped. {T}: Add {R} or {W}. {1}{R}{W}:
/// This land becomes a 2/2 red and white Ox creature until end of turn. It's
/// still a land. Whenever this land attacks, put a +1/+1 counter on target
/// creature you control."
#[test]
fn restless_bivouac_becomes_an_ox_and_grows_a_creature_when_it_attacks() {
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .battlefield(P0, &[RESTLESS_BIVOUAC, GRIZZLY_BEARS])
        .build();
    let bivouac = s.find_on_battlefield(P0, &RESTLESS_BIVOUAC).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = animate_and_attack(&s, bivouac, "Ox creature", Payment::from_pool());
    let chars = s.characteristics(bivouac).unwrap();
    assert_eq!((s.power(bivouac), s.toughness(bivouac)), (Some(2), Some(2)));
    assert!(chars.has_subtype("Ox"));
    assert!(chars.types.contains(&CardType::Land) && chars.types.contains(&CardType::Creature));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(
        s.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Restless Cottage: "{2}{B}{G}: This land becomes a 4/4 black and green
/// Horror creature until end of turn. It's still a land. Whenever this land
/// attacks, create a Food token and exile up to one target card from a
/// graveyard."
#[test]
fn restless_cottage_attacks_for_a_food_and_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .battlefield(P0, &[RESTLESS_COTTAGE])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .build();
    let cottage = s.find_on_battlefield(P0, &RESTLESS_COTTAGE).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = animate_and_attack(&s, cottage, "Horror creature", Payment::from_pool());
    assert_eq!((s.power(cottage), s.toughness(cottage)), (Some(4), Some(4)));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_all(&s);
    assert_eq!(permanents_named(&s, P0, "Food Token").len(), 1);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
}

/// Restless Fortress: "{2}{W}{B}: This land becomes a 1/4 white and black
/// Nightmare creature until end of turn. It's still a land. Whenever this
/// land attacks, defending player loses 2 life and you gain 2 life."
#[test]
fn restless_fortress_drains_two_when_it_attacks() {
    let s = Scenario::new()
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .battlefield(P0, &[RESTLESS_FORTRESS])
        .build();
    let fortress = s.find_on_battlefield(P0, &RESTLESS_FORTRESS).unwrap();
    let s = animate_and_attack(&s, fortress, "Nightmare creature", Payment::from_pool());
    assert_eq!(
        (s.power(fortress), s.toughness(fortress)),
        (Some(1), Some(4))
    );
    let s = resolve_all(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Restless Vinestalk: "{3}{G}{U}: Until end of turn, this land becomes a 5/5
/// green and blue Plant creature with trample. It's still a land. Whenever
/// this land attacks, up to one other target creature has base power and
/// toughness 3/3 until end of turn."
#[test]
fn restless_vinestalk_is_a_five_five_trampler_and_sets_another_creature_to_three_three() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Blue, 1)
        .battlefield(P0, &[RESTLESS_VINESTALK, GRIZZLY_BEARS])
        .build();
    let vinestalk = s.find_on_battlefield(P0, &RESTLESS_VINESTALK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = animate_and_attack(&s, vinestalk, "Plant creature", Payment::from_pool());
    assert_eq!(
        (s.power(vinestalk), s.toughness(vinestalk)),
        (Some(5), Some(5))
    );
    assert!(s.has_keyword(vinestalk, Keyword::Trample));
    // Another creature: not itself.
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(vinestalk)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_all(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Restless Spire: "Whenever this land attacks, scry 1."
#[test]
fn restless_spire_scries_one_when_it_attacks() {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .battlefield(P0, &[RESTLESS_SPIRE])
        .library(P0, &[ISLAND, PLAINS])
        .build();
    let spire = s.find_on_battlefield(P0, &RESTLESS_SPIRE).unwrap();
    let s = animate_and_attack(&s, spire, "Elemental creature", Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            })
        ),
        "scry 1: {:?}",
        s.pending
    );
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(s.player(P0).library.last(), Some(&top), "put on the bottom");
}

/// Restless Spire: "{U}{R}: Until end of turn, this land becomes a 2/1 blue
/// and red Elemental creature with 'During your turn, this creature has
/// first strike.' It's still a land."
#[test]
fn restless_spire_has_first_strike_during_your_turn() {
    for mine in [true, false] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[RESTLESS_SPIRE])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1);
        if !mine {
            sc = sc.active_player(P1);
        }
        let mut s = sc.build();
        if !mine {
            // P1 passes with an empty stack: P0 holds priority.
            s = act(&s, GameAction::pass(P1));
        }
        let spire = s.find_on_battlefield(P0, &RESTLESS_SPIRE).unwrap();
        let index = activated_index(&s, spire);
        let index = s
            .abilities_of(spire)
            .iter()
            .enumerate()
            .skip(index)
            .find(|(_, a)| matches!(a, Ability::Activated(a) if !a.mana_ability))
            .map(|(i, _)| i)
            .unwrap();
        let s = resolve_top(&activate(&s, P0, spire, index, vec![], Payment::from_pool()).unwrap());
        let c = s.characteristics(spire).unwrap();
        assert!(c.is_creature() && c.is_land() && c.has_subtype("Elemental"));
        assert_eq!((s.power(spire), s.toughness(spire)), (Some(2), Some(1)));
        assert_eq!(
            s.has_keyword(spire, Keyword::FirstStrike),
            mine,
            "first strike only during its controller's turn (mine: {mine})"
        );
    }
}
