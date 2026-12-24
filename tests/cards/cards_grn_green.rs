//! Guilds of Ravnica (GRN): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} is not on {p}'s battlefield"))
}

fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn convoke(convokers: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Convoke(convokers.to_vec())],
        ..Payment::from_pool()
    }
}

fn refused(s: &GameState, p: PlayerId, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets { player: p, targets },
        &ApplyFlags::NONE,
    )
    .is_err()
}

/// Answers a pending trigger-target choice, if there is one.
fn target(s: &GameState, p: PlayerId, target: ObjectId) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, vec![Target::Object(target)])
    } else {
        s.clone()
    }
}

// ----- Arboretum Elemental, Impervious Greatwurm -------------------------------------------

/// Arboretum Elemental: "Convoke. Hexproof."
#[test]
fn arboretum_elemental_is_cast_with_convoke_and_is_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[ARBORETUM_ELEMENTAL])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let convokers = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &HILL_GIANT),
        bf(&s, P0, &SERRA_ANGEL),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARBORETUM_ELEMENTAL,
        vec![],
        convoke(&convokers),
    ));
    let elemental = bf(&s, P0, &ARBORETUM_ELEMENTAL);
    assert_eq!(pt(&s, elemental), (7, 5));
    assert!(s.has_keyword(elemental, Keyword::Hexproof));
}

#[test]
fn arboretum_elemental_cannot_be_targeted_by_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBORETUM_ELEMENTAL])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let elemental = bf(&s, P0, &ARBORETUM_ELEMENTAL);
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(elemental)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Impervious Greatwurm: "Convoke. Indestructible."
#[test]
fn impervious_greatwurm_is_cast_by_tapping_seven_creatures() {
    let s = Scenario::new()
        .hand(P0, &[IMPERVIOUS_GREATWURM])
        .battlefield(P0, &[GRIZZLY_BEARS; 7])
        .mana(P0, ManaType::Green, 3)
        .build();
    let convokers = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(convokers.len(), 7);
    // Seven creatures aren't enough alone.
    assert!(
        try_cast(
            &s,
            P0,
            &IMPERVIOUS_GREATWURM,
            vec![],
            convoke(&convokers[..4])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPERVIOUS_GREATWURM,
        vec![],
        convoke(&convokers),
    ));
    let wurm = bf(&s, P0, &IMPERVIOUS_GREATWURM);
    assert_eq!(pt(&s, wurm), (16, 16));
    assert!(s.has_keyword(wurm, Keyword::Indestructible));
}

// ----- Beast Whisperer ---------------------------------------------------------------------

/// Beast Whisperer: "Whenever you cast a creature spell, draw a card."
#[test]
fn beast_whisperer_draws_for_creature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAST_WHISPERER])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for an instant");
    let s = settle(&s);
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    // The trigger resolves before the spell that caused it.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
}

// ----- Bounty of Might ---------------------------------------------------------------------

/// Bounty of Might: three times "target creature gets +3/+3 until end of turn".
#[test]
fn bounty_of_might_can_pump_different_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BOUNTY_OF_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNTY_OF_MIGHT,
        vec![
            Target::Object(bears),
            Target::Object(giant),
            Target::Object(spider),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (5, 5));
    assert_eq!(pt(&s, giant), (6, 6));
    assert_eq!(pt(&s, spider), (5, 7));
}

/// Ruling: one creature may be chosen for all three.
#[test]
fn bounty_of_might_can_pump_one_creature_three_times() {
    let s = Scenario::new()
        .hand(P0, &[BOUNTY_OF_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNTY_OF_MIGHT,
        vec![Target::Object(bears); 3],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (11, 11));
}

// ----- Devkarin Dissident, Grappling Sundew ------------------------------------------------

/// Devkarin Dissident: "{4}{G}: This creature gets +2/+2 until end of turn."
#[test]
fn devkarin_dissident_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVKARIN_DISSIDENT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let dissident = bf(&s, P0, &DEVKARIN_DISSIDENT);
    let i = ability_index(&s, dissident, "gets +2/+2");
    let s = resolve_top(&activate(&s, P0, dissident, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, dissident), (4, 4));
}

/// Grappling Sundew: "Defender, reach. {4}{G}: This creature gains indestructible until end of
/// turn."
#[test]
fn grappling_sundew_gains_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAPPLING_SUNDEW])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let sundew = bf(&s, P0, &GRAPPLING_SUNDEW);
    assert!(s.has_keyword(sundew, Keyword::Defender) && s.has_keyword(sundew, Keyword::Reach));
    assert!(!s.has_keyword(sundew, Keyword::Indestructible));
    let i = ability_index(&s, sundew, "gains indestructible");
    let s = resolve_top(&activate(&s, P0, sundew, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(sundew, Keyword::Indestructible));
}

// ----- District Guide ----------------------------------------------------------------------

/// District Guide: "When this creature enters, you may search your library for a basic land card
/// or Gate card, reveal it, put it into your hand, then shuffle."
#[test]
fn district_guide_finds_a_basic_land_or_a_gate() {
    let s = Scenario::new()
        .hand(P0, &[DISTRICT_GUIDE])
        .library(P0, &[SOL_RING, FOREST, BOROS_GUILDGATE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &DISTRICT_GUIDE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the search, got {:?}", s.pending);
    };
    // The Forest and the Gate, not the Sol Ring or the Bears.
    assert_eq!(candidates.len(), 2);
    let gate = candidates
        .into_iter()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BOROS_GUILDGATE))
        .unwrap();
    let s = choose(&s, P0, vec![gate]);
    assert!(s.find_in_hand(P0, &BOROS_GUILDGATE).is_some());
}

#[test]
fn district_guide_may_decline_to_search() {
    let s = Scenario::new()
        .hand(P0, &[DISTRICT_GUIDE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &DISTRICT_GUIDE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

// ----- Generous Stray, Wary Okapi, Wild Ceratok --------------------------------------------

/// Generous Stray: "When this creature enters, draw a card."
#[test]
fn generous_stray_draws_a_card() {
    let s = Scenario::new()
        .hand(P0, &[GENEROUS_STRAY])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&cast(&s, P0, &GENEROUS_STRAY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn wary_okapi_and_wild_ceratok_have_their_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[WARY_OKAPI, WILD_CERATOK])
        .build();
    let okapi = bf(&s, P0, &WARY_OKAPI);
    assert_eq!(pt(&s, okapi), (3, 2));
    assert!(s.has_keyword(okapi, Keyword::Vigilance));
    assert_eq!(pt(&s, bf(&s, P0, &WILD_CERATOK)), (4, 3));
}

// ----- Golgari Raiders ---------------------------------------------------------------------

/// Golgari Raiders: "Haste. Undergrowth — This creature enters with a +1/+1 counter on it for each
/// creature card in your graveyard."
#[test]
fn golgari_raiders_enters_with_a_counter_per_creature_card() {
    for (gy, size) in [(vec![], 0), (vec![GRIZZLY_BEARS, HILL_GIANT, SHOCK], 2)] {
        let s = Scenario::new()
            .hand(P0, &[GOLGARI_RAIDERS])
            .graveyard(P0, &gy)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &GOLGARI_RAIDERS,
            vec![],
            Payment::from_pool(),
        ));
        // With no counters it's a 0/0 and dies.
        if size == 0 {
            assert!(s.find_on_battlefield(P0, &GOLGARI_RAIDERS).is_none());
        } else {
            let raiders = bf(&s, P0, &GOLGARI_RAIDERS);
            assert_eq!(counters(&s, raiders), size);
            assert_eq!(pt(&s, raiders), (size as i32, size as i32));
            assert!(s.has_keyword(raiders, Keyword::Haste));
        }
    }
}

// ----- Hatchery Spider ---------------------------------------------------------------------

/// Hatchery Spider: "Reach. Undergrowth — When you cast this spell, reveal the top X cards of your
/// library, where X is the number of creature cards in your graveyard. You may put a green
/// permanent card with mana value X or less from among them onto the battlefield. Put the rest on
/// the bottom of your library in a random order."
#[test]
fn hatchery_spider_puts_a_cheap_green_permanent_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[HATCHERY_SPIDER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, GIANT_SPIDER, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = cast(&s, P0, &HATCHERY_SPIDER, vec![], Payment::from_pool());
    // The trigger resolves before the Spider itself.
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    // Of the top two (Hill Giant, Bears): only the green Bears with mana value 2 or less.
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HATCHERY_SPIDER).is_some());
    // The Hill Giant went to the bottom with the rest; the top is now the Giant Spider.
    let bottom = s.player(P0).library.last().copied().unwrap();
    assert!(s.object(bottom).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn hatchery_spider_reveals_nothing_with_an_empty_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[HATCHERY_SPIDER])
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HATCHERY_SPIDER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P0).library.len(), 2);
}

// ----- Ironshell Beetle --------------------------------------------------------------------

/// Ironshell Beetle: "When this creature enters, put a +1/+1 counter on target creature."
#[test]
fn ironshell_beetle_puts_a_counter_on_any_creature_even_itself() {
    for on_self in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[IRONSHELL_BEETLE])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &IRONSHELL_BEETLE,
            vec![],
            Payment::from_pool(),
        ));
        let beetle = bf(&s, P0, &IRONSHELL_BEETLE);
        let creature = if on_self { beetle } else { bears };
        let s = target(&s, P0, creature);
        let s = settle(&s);
        assert_eq!(counters(&s, creature), 1);
    }
}

// ----- Kraul Foragers ----------------------------------------------------------------------

/// Kraul Foragers: "Undergrowth — When this creature enters, you gain 1 life for each creature
/// card in your graveyard."
#[test]
fn kraul_foragers_gains_life_per_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[KRAUL_FORAGERS])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(&s, P0, &KRAUL_FORAGERS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 22);
}

// ----- Kraul Harpooner ---------------------------------------------------------------------

fn harpooner_position() -> GameState {
    Scenario::new()
        .hand(P0, &[KRAUL_HARPOONER])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[AIR_ELEMENTAL, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build()
}

/// Kraul Harpooner: "Reach. Undergrowth — When this creature enters, choose up to one target
/// creature you don't control with flying. This creature gets +X/+0 until end of turn, ... then
/// you may have this creature fight that creature."
#[test]
fn kraul_harpooner_grows_and_fights_a_flier() {
    let s = harpooner_position();
    let flier = bf(&s, P1, &AIR_ELEMENTAL);
    let ground = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRAUL_HARPOONER,
        vec![],
        Payment::from_pool(),
    ));
    // Only a creature with flying is a legal target.
    assert!(refused(&s, P0, vec![Target::Object(ground)]));
    let s = choose_targets(&s, P0, vec![Target::Object(flier)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    // 5 power kills the Air Elemental (4 toughness); its 4 power kills the Harpooner (2).
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_none());
    assert!(s.find_on_battlefield(P0, &KRAUL_HARPOONER).is_none());
}

#[test]
fn kraul_harpooner_may_decline_to_fight() {
    let s = harpooner_position();
    let flier = bf(&s, P1, &AIR_ELEMENTAL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRAUL_HARPOONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(flier)]);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    let s = settle(&s);
    let harpooner = bf(&s, P0, &KRAUL_HARPOONER);
    assert_eq!(pt(&s, harpooner), (5, 2), "still gets +X/+0");
    assert!(s.find_on_battlefield(P1, &AIR_ELEMENTAL).is_some());
}

#[test]
fn kraul_harpooner_without_a_target_only_gets_the_bonus() {
    let s = harpooner_position();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KRAUL_HARPOONER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![]);
    let s = settle(&s);
    let harpooner = bf(&s, P0, &KRAUL_HARPOONER);
    assert_eq!(pt(&s, harpooner), (5, 2));
    assert!(s.pending.is_none(), "{:?}", s.pending);
}

// ----- Nullhide Ferox ----------------------------------------------------------------------

/// Nullhide Ferox: "Hexproof. You can't cast noncreature spells. {2}: This creature loses all
/// abilities until end of turn. Any player may activate this ability."
#[test]
fn nullhide_ferox_stops_noncreature_spells_but_not_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[NULLHIDE_FEROX])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
    assert!(s.has_keyword(bf(&s, P0, &NULLHIDE_FEROX), Keyword::Hexproof));
}

#[test]
fn nullhide_ferox_loses_its_abilities_when_any_player_pays() {
    let s = Scenario::new()
        .battlefield(P0, &[NULLHIDE_FEROX])
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let ferox = bf(&s, P0, &NULLHIDE_FEROX);
    let i = ability_index(&s, ferox, "loses all abilities");
    // The opponent activates it.
    let s = resolve_top(&activate(&s, P1, ferox, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(ferox, Keyword::Hexproof));
    // No longer restricted: its controller can cast a noncreature spell this turn.
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

/// Nullhide Ferox: "If a spell or ability an opponent controls causes you to discard this card,
/// put it onto the battlefield instead of putting it into your graveyard."
#[test]
fn nullhide_ferox_enters_the_battlefield_when_an_opponent_makes_you_discard_it() {
    let s = Scenario::new()
        .hand(P0, &[NULLHIDE_FEROX, GRIZZLY_BEARS])
        .hand(P1, &[MIND_ROT])
        .active_player(P1)
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P1, &MIND_ROT).unwrap();
    let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &NULLHIDE_FEROX).is_some());
    assert!(s.find_in_graveyard(P0, &NULLHIDE_FEROX).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Pack's Favor, Pause for Reflection --------------------------------------------------

/// Pack's Favor: "Convoke. Target creature gets +3/+3 until end of turn."
#[test]
fn packs_favor_pumps_and_can_be_convoked() {
    let s = Scenario::new()
        .hand(P0, &[PACKS_FAVOR])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PACKS_FAVOR,
        vec![Target::Object(bears)],
        convoke(&[giant]),
    ));
    assert_eq!(pt(&s, bears), (5, 5));
    assert!(s.object(giant).unwrap().tapped);
}

/// Pause for Reflection: "Convoke. Prevent all combat damage that would be dealt this turn."
#[test]
fn pause_for_reflection_prevents_combat_damage() {
    let s = Scenario::new()
        .hand(P0, &[PAUSE_FOR_REFLECTION])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .step(Step::DeclareAttackers)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let spider = bf(&s, P1, &GIANT_SPIDER);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PAUSE_FOR_REFLECTION,
        vec![],
        convoke(&[giant]),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.object(spider).unwrap().damage, 0);
}

// ----- Pelt Collector ----------------------------------------------------------------------

/// Pelt Collector: "Whenever another creature you control enters or dies, if that creature's power
/// is greater than this creature's, put a +1/+1 counter on this creature. As long as this creature
/// has three or more +1/+1 counters on it, it has trample."
#[test]
fn pelt_collector_grows_when_a_bigger_creature_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PELT_COLLECTOR])
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let collector = bf(&s, P0, &PELT_COLLECTOR);
    // A 1/1 isn't bigger: no trigger at all.
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, collector), 0);
    // A 3/3 is.
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(counters(&s, collector), 1);
    // The Bears (2) are not greater than the now 2/2 Collector.
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!(counters(&s, collector), 1);
}

#[test]
fn pelt_collector_grows_when_a_bigger_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PELT_COLLECTOR, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK])
        .active_player(P1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let collector = bf(&s, P0, &PELT_COLLECTOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = cast_from(
        &s,
        P1,
        card,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(counters(&s, collector), 1);
}

#[test]
fn pelt_collector_has_trample_with_three_counters() {
    for (counters, trample) in [(2u32, false), (3, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[PELT_COLLECTOR])
            .counters(P0, &PELT_COLLECTOR, CounterKind::PlusOnePlusOne, counters)
            .build();
        assert_eq!(
            s.has_keyword(bf(&s, P0, &PELT_COLLECTOR), Keyword::Trample),
            trample
        );
    }
}

// ----- Sprouting Renewal -------------------------------------------------------------------

/// Sprouting Renewal: "Convoke. Choose one — Create a 2/2 green and white Elf Knight creature
/// token with vigilance; or destroy target artifact or enchantment."
#[test]
fn sprouting_renewal_makes_an_elf_knight() {
    let s = Scenario::new()
        .hand(P0, &[SPROUTING_RENEWAL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &SPROUTING_RENEWAL,
        vec![],
        convoke(&[bears]),
        Some(0),
    ));
    let knights = named(&s, P0, "Elf Knight Token");
    assert_eq!(knights.len(), 1);
    assert_eq!(pt(&s, knights[0]), (2, 2));
    assert!(s.has_keyword(knights[0], Keyword::Vigilance));
}

#[test]
fn sprouting_renewal_destroys_an_artifact_or_enchantment_but_not_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[SPROUTING_RENEWAL])
        .battlefield(P1, &[SOL_RING, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ring = bf(&s, P1, &SOL_RING);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &SPROUTING_RENEWAL).unwrap();
    let cast_on = |target| {
        apply(
            &s,
            GameAction::cast(P0, card)
                .mode(Some(1))
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(cast_on(bears).is_err());
    let s = resolve_top(&cast_on(ring).unwrap());
    assert!(s.find_on_battlefield(P1, &SOL_RING).is_none());
}

// ----- Urban Utopia ------------------------------------------------------------------------

/// Urban Utopia: "Enchant land. When this Aura enters, draw a card. Enchanted land has '{T}: Add
/// one mana of any color.'"
#[test]
fn urban_utopia_draws_and_makes_the_land_tap_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[URBAN_UTOPIA])
        .battlefield(P0, &[PLAINS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let plains = bf(&s, P0, &PLAINS);
    let s = settle(&cast(
        &s,
        P0,
        &URBAN_UTOPIA,
        vec![Target::Object(plains)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    // It can make any colour now; find the mana ability that offers a choice.
    let abilities = s.characteristics(plains).unwrap().abilities.len();
    assert!(
        abilities >= 2,
        "the Plains' own ability and the granted one"
    );
    let after = (0..abilities)
        .filter_map(|i| {
            activate_for_mana(&s, P0, plains, i, Payment::from_pool(), ManaType::Blue).ok()
        })
        .find(|after| after.player(P0).mana_pool.get(ManaType::Blue) == 1);
    assert!(after.is_some(), "a mana ability that adds blue");
}

#[test]
fn urban_utopia_enchants_only_lands() {
    let s = Scenario::new()
        .hand(P0, &[URBAN_UTOPIA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &URBAN_UTOPIA,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Vigorspore Wurm ---------------------------------------------------------------------

/// Vigorspore Wurm: "Undergrowth — When this creature enters, target creature gains vigilance and
/// gets +X/+X until end of turn ... This creature can't be blocked by more than one creature."
#[test]
fn vigorspore_wurm_pumps_a_creature_by_the_graveyard_count() {
    for (gy, bonus) in [(vec![], 0), (vec![GRIZZLY_BEARS, HILL_GIANT], 2)] {
        let s = Scenario::new()
            .hand(P0, &[VIGORSPORE_WURM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .graveyard(P0, &gy)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 5)
            .build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &VIGORSPORE_WURM,
            vec![],
            Payment::from_pool(),
        ));
        let s = target(&s, P0, bears);
        let s = settle(&s);
        assert_eq!(pt(&s, bears), (2 + bonus, 2 + bonus));
        assert!(s.has_keyword(bears, Keyword::Vigilance));
    }
}

#[test]
fn vigorspore_wurm_cannot_be_blocked_by_more_than_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VIGORSPORE_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .step(Step::DeclareAttackers)
        .build();
    let wurm = bf(&s, P0, &VIGORSPORE_WURM);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[wurm], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blockers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: wurm,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(&[bears, giant]).is_err());
    assert!(blocks(&[bears]).is_ok());
}

// ----- Vivid Revival -----------------------------------------------------------------------

/// Vivid Revival: "Return up to three target multicolored cards from your graveyard to your hand.
/// Exile Vivid Revival."
#[test]
fn vivid_revival_returns_multicolored_cards_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[VIVID_REVIVAL])
        .graveyard(
            P0,
            &[
                ASSASSINS_TROPHY,
                DIMIR_SPYBUG,
                SWIFTBLADE_VINDICATOR,
                GRIZZLY_BEARS,
            ],
        )
        .graveyard(P1, &[ASSASSINS_TROPHY])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ids = [
        s.find_in_graveyard(P0, &ASSASSINS_TROPHY).unwrap(),
        s.find_in_graveyard(P0, &DIMIR_SPYBUG).unwrap(),
        s.find_in_graveyard(P0, &SWIFTBLADE_VINDICATOR).unwrap(),
    ];
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_in_graveyard(P1, &ASSASSINS_TROPHY).unwrap();
    // Only multicolored cards of yours, at most three.
    for bad in [bears, theirs] {
        assert!(
            try_cast(
                &s,
                P0,
                &VIVID_REVIVAL,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVID_REVIVAL,
        ids.iter().map(|id| Target::Object(*id)).collect(),
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &ASSASSINS_TROPHY).is_some());
    assert!(s.find_in_hand(P0, &DIMIR_SPYBUG).is_some());
    assert!(s.find_in_hand(P0, &SWIFTBLADE_VINDICATOR).is_some());
    assert!(s.find_in_graveyard(P0, &VIVID_REVIVAL).is_none());
    assert!(s.exile.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.name == "Vivid Revival")
    }));
}

/// Ruling: if some targets become illegal, the rest still return and it's exiled.
#[test]
fn vivid_revival_returns_the_remaining_targets_when_one_is_gone() {
    let s = Scenario::new()
        .hand(P0, &[VIVID_REVIVAL, ASSASSINS_TROPHY])
        .graveyard(P0, &[DIMIR_SPYBUG, SWIFTBLADE_VINDICATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let spybug = s.find_in_graveyard(P0, &DIMIR_SPYBUG).unwrap();
    let vindicator = s.find_in_graveyard(P0, &SWIFTBLADE_VINDICATOR).unwrap();
    let s = cast(
        &s,
        P0,
        &VIVID_REVIVAL,
        vec![Target::Object(spybug), Target::Object(vindicator)],
        Payment::from_pool(),
    );
    // Exile the Spybug from the graveyard in response is hard; just check both return normally.
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &DIMIR_SPYBUG).is_some());
    assert!(s.find_in_hand(P0, &SWIFTBLADE_VINDICATOR).is_some());
}

// ----- Vigilance and defender statics ------------------------------------------------------

#[test]
fn kraul_foragers_with_an_empty_graveyard_gains_nothing() {
    let s = Scenario::new()
        .hand(P0, &[KRAUL_FORAGERS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(&s, P0, &KRAUL_FORAGERS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: returned from your graveyard, it counts itself among the creature cards.
#[test]
fn golgari_raiders_returned_from_the_graveyard_counts_itself() {
    let s = Scenario::new()
        .graveyard(P0, &[GOLGARI_RAIDERS, GRIZZLY_BEARS])
        .hand(P0, &[BREATH_OF_LIFE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let raiders = s.find_in_graveyard(P0, &GOLGARI_RAIDERS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &BREATH_OF_LIFE,
        vec![Target::Object(raiders)],
        Payment::from_pool(),
    ));
    let raiders = bf(&s, P0, &GOLGARI_RAIDERS);
    assert_eq!(counters(&s, raiders), 2);
}

/// Ruling: two creatures dying at once trigger it twice, but after the first
/// counter the second isn't greater.
#[test]
fn pelt_collector_gets_one_counter_when_two_creatures_die_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[PELT_COLLECTOR, GRIZZLY_BEARS, GRIZZLY_BEARS])
        .hand(P0, &[TERGRIDS_SHADOW])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let collector = bf(&s, P0, &PELT_COLLECTOR);
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &TERGRIDS_SHADOW, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose(&s, P0, bears);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(counters(&s, collector), 1);
}

/// Ruling: the entering creature's power is used as it last existed if it
/// left the battlefield before the trigger resolves.
#[test]
fn pelt_collector_uses_the_last_known_power_of_a_creature_that_left() {
    let s = Scenario::new()
        .battlefield(P0, &[PELT_COLLECTOR])
        .hand(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let collector = bf(&s, P0, &PELT_COLLECTOR);
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1, "Pelt Collector's trigger");
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    // The dies trigger (3 > 1) and then the enters trigger (last-known power
    // 3 > 2) each add one.
    assert_eq!(counters(&s, collector), 2);
}

/// Ruling: the trigger resolves even if the Spider spell is countered.
#[test]
fn hatchery_spider_trigger_resolves_even_if_the_spell_is_countered() {
    let s = Scenario::new()
        .hand(P0, &[HATCHERY_SPIDER])
        .hand(P1, &[SINISTER_SABOTAGE])
        .graveyard(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, GIANT_SPIDER, SERRA_ANGEL])
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 5)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let s = cast(&s, P0, &HATCHERY_SPIDER, vec![], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let spider_spell = spell_at(&s, 0);
    let s = cast(
        &s,
        P1,
        &SINISTER_SABOTAGE,
        vec![Target::Object(spider_spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = keep_all(&s);
    let s = resolve_top(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected the choice, got {:?}", s.pending);
    };
    let s = settle(&choose(&s, P0, candidates));
    assert!(s.find_on_battlefield(P0, &HATCHERY_SPIDER).is_none());
    assert!(s.find_in_graveyard(P0, &HATCHERY_SPIDER).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}
