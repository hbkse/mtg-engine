//! Behaviour tests for the multicolor Battle for Zendikar (BFZ) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn declare(attackers: &[ObjectId]) -> GameAction {
    GameAction::declare_attackers(
        P0,
        attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(P1),
            })
            .collect(),
    )
    .build()
}

// ----- Angelic Captain -----

#[test]
fn angelic_captain_grows_for_each_other_attacking_ally() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[ANGELIC_CAPTAIN, EXPEDITION_ENVOY, AFFA_PROTECTOR, BEAR_CUB],
        )
        .build();
    let c = bf(&s, P0, &ANGELIC_CAPTAIN);
    let envoy = bf(&s, P0, &EXPEDITION_ENVOY);
    let affa = bf(&s, P0, &AFFA_PROTECTOR);
    let cub = bf(&s, P0, &BEAR_CUB);
    // Two other Allies and a non-Ally attack; the Protector stays home.
    let s = act(&s, declare(&[c, envoy, cub]));
    let s = settle(&s);
    assert_eq!((s.power(c), s.toughness(c)), (Some(5), Some(4)));
    let _ = affa;
}

// ----- Bring to Light -----

#[test]
fn bring_to_light_finds_a_spell_up_to_the_colors_spent_and_casts_it_free() {
    let s = Scenario::new()
        .hand(P0, &[BRING_TO_LIGHT])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, CLOUD_MANTA])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let manta = find_in_library(&s, P0, &CLOUD_MANTA).unwrap();
    let s = resolve_top(&cast_pool(&s, &BRING_TO_LIGHT, vec![]));
    // Two colors: mana value 2 or less (the Bolt and the Bear, not the Manta).
    assert!(try_choose(&s, manta).is_err());
    let s = choose(&s, P0, vec![bolt]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => cast_from(&s, P0, card, vec![Target::Player(P1)], free()).unwrap(),
        other => panic!("expected a cast offer, got {other:?}"),
    };
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
}

fn try_choose(s: &GameState, id: ObjectId) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![id],
        },
        &ApplyFlags::NONE,
    )
}

// ----- Drana's Emissary, Grove Rumbler, Resolute Blademaster -----

#[test]
fn dranas_emissary_drains_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[DRANAS_EMISSARY])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
    assert!(s.has_keyword(bf(&s, P0, &DRANAS_EMISSARY), Keyword::Flying));
}

#[test]
fn grove_rumbler_gets_plus_two_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[GROVE_RUMBLER])
        .hand(P0, &[FOREST])
        .build();
    let g = bf(&s, P0, &GROVE_RUMBLER);
    assert!(s.has_keyword(g, Keyword::Trample));
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(g), s.toughness(g)), (Some(5), Some(5)));
}

#[test]
fn resolute_blademaster_gives_double_strike_on_rally() {
    let s = Scenario::new()
        .battlefield(P0, &[RESOLUTE_BLADEMASTER, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXPEDITION_ENVOY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
    assert!(s.has_keyword(cub, Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P1, &BEAR_CUB), Keyword::DoubleStrike));
}

// ----- Grovetender Druids -----

#[test]
fn grovetender_druids_makes_a_plant_if_you_pay() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GROVETENDER_DRUIDS])
            .mana(P0, ManaType::Green, 3)
            .mana(P0, ManaType::White, 2)
            .build()
    };
    let s = resolve_top(&cast_pool(&build(), &GROVETENDER_DRUIDS, vec![]));
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Plant Token").len(), 1);
    let s = resolve_top(&cast_pool(&build(), &GROVETENDER_DRUIDS, vec![]));
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(tokens_named(&s, P0, "Plant Token").is_empty());
}

// ----- Kiora, Master of the Depths -----

#[test]
fn kiora_plus_one_untaps_up_to_one_creature_and_one_land() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_MASTER_OF_THE_DEPTHS])
        .battlefield_tapped(P0, &[BEAR_CUB, FOREST])
        .build();
    let k = bf(&s, P0, &KIORA_MASTER_OF_THE_DEPTHS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let forest = bf(&s, P0, &FOREST);
    let i = ability_index(&s, k, "Untap up to one");
    let s = settle(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![obj(cub), obj(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(cub).unwrap().tapped && !s.object(forest).unwrap().tapped);
}

/// Kiora, Master of the Depths: "up to one target land": any land, an
/// opponent's too.
#[test]
fn kiora_plus_one_may_untap_an_opponents_land() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_MASTER_OF_THE_DEPTHS])
        .battlefield_tapped(P1, &[FOREST])
        .build();
    let k = bf(&s, P0, &KIORA_MASTER_OF_THE_DEPTHS);
    let forest = bf(&s, P1, &FOREST);
    let i = ability_index(&s, k, "Untap up to one");
    let s = settle(
        &activate(
            &s,
            P0,
            k,
            i,
            vec![Target::Unchosen, obj(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn kiora_minus_two_takes_a_creature_and_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_MASTER_OF_THE_DEPTHS])
        .library(P0, &[BEAR_CUB, CLOUD_MANTA, FOREST, LIGHTNING_BOLT, ISLAND])
        .build();
    let k = bf(&s, P0, &KIORA_MASTER_OF_THE_DEPTHS);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let i = ability_index(&s, k, "Reveal the top four");
    let s = activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![cub, forest]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // The rest of the four go to the graveyard.
    assert!(s.find_in_graveyard(P0, &CLOUD_MANTA).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert!(
        find_in_library(&s, P0, &ISLAND).is_some(),
        "the fifth stays"
    );
}

#[test]
fn kiora_ultimate_makes_octopuses_and_an_emblem_that_fights() {
    let s = Scenario::new()
        .battlefield(P0, &[KIORA_MASTER_OF_THE_DEPTHS])
        .counters(P0, &KIORA_MASTER_OF_THE_DEPTHS, CounterKind::Loyalty, 4)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let k = bf(&s, P0, &KIORA_MASTER_OF_THE_DEPTHS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, k, "emblem");
    let mut s = activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap();
    // Each Octopus entering after the emblem triggers it: decline to fight.
    let mut guard = 0;
    while (s.pending.is_some() || !s.stack.is_empty()) && guard < 20 {
        guard += 1;
        s = match s.pending.clone() {
            Some(Decision::TriggerTargets { .. }) => choose_targets(&s, P0, vec![obj(theirs)]),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            }) => option(&s, P0, 0),
            Some(other) => panic!("unexpected {other:?}"),
            None => resolve_top(&s),
        };
    }
    let o = tokens_named(&s, P0, "Octopus Token");
    assert_eq!(o.len(), 3);
    assert_eq!((s.power(o[0]), s.toughness(o[0])), (Some(8), Some(8)));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    // A Bear entering may fight target creature (and does).
    let s = resolve_top(&cast_pool(&s, &BEAR_CUB, vec![]));
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- March from the Tomb -----

#[test]
fn march_from_the_tomb_returns_allies_with_total_mana_value_eight_or_less() {
    let s = Scenario::new()
        .graveyard(
            P0,
            &[ANGEL_OF_RENEWAL, EXPEDITION_ENVOY, MAKINDI_PATROL, BEAR_CUB],
        )
        .hand(P0, &[MARCH_FROM_THE_TOMB])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 2)
        .build();
    let angel = s.find_in_graveyard(P0, &ANGEL_OF_RENEWAL).unwrap(); // 6
    let envoy = s.find_in_graveyard(P0, &EXPEDITION_ENVOY).unwrap(); // 1
    let patrol = s.find_in_graveyard(P0, &MAKINDI_PATROL).unwrap(); // 3
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    // 6 + 3 is too much; a non-Ally isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &MARCH_FROM_THE_TOMB,
            vec![obj(angel), obj(patrol)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(
        try_cast(
            &s,
            P0,
            &MARCH_FROM_THE_TOMB,
            vec![obj(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(
        &s,
        &MARCH_FROM_THE_TOMB,
        vec![obj(angel), obj(envoy)],
    ));
    assert!(s.find_on_battlefield(P0, &ANGEL_OF_RENEWAL).is_some());
    assert!(s.find_on_battlefield(P0, &EXPEDITION_ENVOY).is_some());
}

// ----- Munda, Ambush Leader -----

#[test]
fn munda_puts_revealed_allies_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MUNDA_AMBUSH_LEADER])
        .library(
            P0,
            &[BEAR_CUB, EXPEDITION_ENVOY, FOREST, MAKINDI_PATROL, ISLAND],
        )
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let envoy = find_in_library(&s, P0, &EXPEDITION_ENVOY).unwrap();
    let patrol = find_in_library(&s, P0, &MAKINDI_PATROL).unwrap();
    let s = resolve_top(&cast_pool(&s, &MUNDA_AMBUSH_LEADER, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![envoy, patrol]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        _ => s,
    };
    let s = if let Some(Decision::EffectChoice {
        choice: EffectChoice::OrderCards { cards, .. },
        ..
    }) = s.pending.clone()
    {
        choose(&s, P0, cards)
    } else {
        s
    };
    let top = s.player(P0).library[0];
    let name = s.object(top).unwrap().card.name.clone();
    assert!(name == "Expedition Envoy" || name == "Makindi Patrol");
    assert_eq!(s.player(P0).library.len(), 5);
}

// ----- Noyan Dar, Roil Shaper -----

#[test]
fn noyan_dar_animates_a_land_when_you_cast_an_instant() {
    let s = Scenario::new()
        .battlefield(P0, &[NOYAN_DAR_ROIL_SHAPER, FOREST])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let noyan = bf(&s, P0, &NOYAN_DAR_ROIL_SHAPER);
    let s = cast_pool(&s, &GIANT_GROWTH, vec![obj(noyan)]);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

// ----- Omnath, Locus of Rage -----

#[test]
fn omnath_makes_elementals_and_shoots_when_one_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNATH_LOCUS_OF_RAGE])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = settle(&play_land(&s, P0, &FOREST));
    let e = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(e.len(), 1);
    assert_eq!((s.power(e[0]), s.toughness(e[0])), (Some(5), Some(5)));
    // Omnath dying triggers himself: 3 damage to any target.
    let o = bf(&s, P0, &OMNATH_LOCUS_OF_RAGE);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let mut s = s;
    for _ in 0..2 {
        s.priority = Some(P1);
        s = resolve_top(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(o)],
            Payment::from_pool(),
        ));
    }
    let s = choose_targets(&s, P0, vec![obj(theirs)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Skyrider Elf -----

#[test]
fn skyrider_elf_enters_with_a_counter_per_color() {
    let s = Scenario::new()
        .hand(P0, &[SKYRIDER_ELF])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&cast_pool(&s, &SKYRIDER_ELF, vec![]));
    let e = bf(&s, P0, &SKYRIDER_ELF);
    assert_eq!(counters(&s, e), 2);
    assert!(s.has_keyword(e, Keyword::Flying));
}

// ----- Veteran Warleader -----

#[test]
fn veteran_warleader_counts_creatures_and_grants_a_chosen_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_WARLEADER, EXPEDITION_ENVOY, BEAR_CUB])
        .build();
    let w = bf(&s, P0, &VETERAN_WARLEADER);
    let envoy = bf(&s, P0, &EXPEDITION_ENVOY);
    assert_eq!((s.power(w), s.toughness(w)), (Some(3), Some(3)));
    let i = ability_index(&s, w, "Tap another untapped Ally");
    // Cost: tap the other Ally.
    let t = activate(
        &s,
        P0,
        w,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![envoy])],
            ..Payment::default()
        },
    )
    .unwrap();
    let t = resolve_top(&t);
    let t = option(&t, P0, 2);
    assert!(t.has_keyword(w, Keyword::Trample));
    assert!(t.object(envoy).unwrap().tapped);
}

/// Fathom Feeder: {3}{U}{B}: draw a card, and each opponent exiles the top
/// card of their library.
#[test]
fn fathom_feeder_draws_and_mills_to_exile() {
    let s = Scenario::new()
        .battlefield(P0, &[FATHOM_FEEDER])
        .mana(P0, ManaType::Blue, 4)
        .mana(P0, ManaType::Black, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &FATHOM_FEEDER).unwrap();
    assert!(s.characteristics(id).unwrap().colors.is_empty());
    let ability = queries::abilities(&s, id, None)
        .iter()
        .position(|a| a.label.starts_with("{3}{U}{B}"))
        .unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, id, ability)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).library.len(), 2);
    assert_eq!(s.exile.len(), 1);
}

/// The payment for a spell cast for its awaken cost (its printed
/// alternative cost, rule 702.113a), from the mana pool.
fn awaken_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// The land is a 0/0 Elemental creature land with haste and `n` +1/+1
/// counters (rule 702.113a).
fn assert_awakened(s: &GameState, land: ObjectId, n: i32) {
    let c = s.characteristics(land).unwrap();
    assert!(c.is_land() && c.is_creature(), "an awakened land");
    assert!(c.subtypes.iter().any(|t| t == "Elemental"));
    assert!(s.has_keyword(land, Keyword::Haste));
    assert_eq!((s.power(land), s.toughness(land)), (Some(n), Some(n)));
}

/// Casts `card` from P0's hand for its awaken cost with these targets (the
/// land last) and resolves it.
fn cast_awakened(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(awaken_cost())
            .build(),
    ))
}

/// Roil Spout: put target creature on top of its owner's library.
#[test]
fn roil_spout_tucks_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ROIL_SPOUT])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let land = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let s = cast_awakened(
        &s,
        &ROIL_SPOUT,
        vec![Target::Object(angel), Target::Object(land)],
    );
    assert_eq!(s.player(P1).library.len(), 1);
    assert_awakened(&s, land, 4);
}

/// Ulamog's Nullifier: flash, flying; entering, it may put two cards an
/// opponent owns from exile into the graveyard to counter target spell.
#[test]
fn ulamogs_nullifier_processes_two_to_counter() {
    let s = Scenario::new()
        .hand(P0, &[ULAMOGS_NULLIFIER])
        .hand(P1, &[LIGHTNING_BOLT])
        .exile(P1, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Black, 2)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &ULAMOGS_NULLIFIER, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let bolt = s
        .stack
        .iter()
        .find_map(|e| match e.source {
            mtg_engine::stack::StackSource::Spell(id) => Some(id),
            _ => None,
        })
        .unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bolt)])
    } else {
        s
    };
    let picks = exiled_owned_by(&s, P1)[..2].to_vec();
    let s = accept_and_choose(&resolve_top(&s), P0, picks);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}
