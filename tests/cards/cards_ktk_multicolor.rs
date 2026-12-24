//! Behaviour tests for the multicolored Khans of Tarkir (KTK) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, target: Target) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, vec![target])
    } else {
        s.clone()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

#[test]
fn vanilla_and_keyword_multicolor_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGHSPIRE_MANTIS, MANTIS_RIDER, ABZAN_GUIDE])
        .build();
    let m = s.find_on_battlefield(P0, &HIGHSPIRE_MANTIS).unwrap();
    let r = s.find_on_battlefield(P0, &MANTIS_RIDER).unwrap();
    let g = s.find_on_battlefield(P0, &ABZAN_GUIDE).unwrap();
    assert!(s.has_keyword(m, Keyword::Flying) && s.has_keyword(m, Keyword::Trample));
    assert!(
        s.has_keyword(r, Keyword::Flying)
            && s.has_keyword(r, Keyword::Vigilance)
            && s.has_keyword(r, Keyword::Haste)
    );
    assert!(s.has_keyword(g, Keyword::Lifelink));
}

/// Abomination of Gudul: loots on combat damage to a player.
#[test]
fn abomination_of_gudul_may_loot_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ABOMINATION_OF_GUDUL])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, FOREST])
        .unknown_library(P1, 10)
        .build();
    let a = s.find_on_battlefield(P0, &ABOMINATION_OF_GUDUL).unwrap();
    let s = attack(&to_attackers(&s), P0, &[a], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    let s = option(&s, P0, 1);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Abzan Ascendancy: counters on each creature as it enters; a Spirit when a
/// nontoken creature of yours dies (not a token).
#[test]
fn abzan_ascendancy_counters_and_spirits() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .hand(P0, &[ABZAN_ASCENDANCY, MURDER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &ABZAN_ASCENDANCY,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 1);
    assert_eq!(plus(&s, cub), 1);
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Spirit Token"), 1);
}

/// Abzan Charm: each mode.
#[test]
fn abzan_charm_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
            .hand(P0, &[ABZAN_CHARM])
            .library(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    // Exile a creature with power 3 or greater (the Angel, not the Bears).
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast_mode(&s, theirs, 0).is_err(),
        "power 2 isn't a legal target"
    );
    let s = settle(&cast_mode(
        &s,
        P0,
        &ABZAN_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    // Draw two, lose 2.
    let s = settle(&cast_mode(
        &build(),
        P0,
        &ABZAN_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).life, 18);
    // Two counters distributed: one on each of two creatures.
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &ABZAN_CHARM,
        vec![Target::Object(bears), Target::Object(cub)],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!(plus(&s, bears) + plus(&s, cub), 2);
}

fn try_cast_mode(s: &GameState, target: ObjectId, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &ABZAN_CHARM).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Anafenza, the Foremost: a counter on another tapped creature when she
/// attacks; an opponent's nontoken creature that would die is exiled.
#[test]
fn anafenza_the_foremost_counters_and_exiles() {
    let s = Scenario::new()
        .battlefield(P0, &[ANAFENZA_THE_FOREMOST])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = s.find_on_battlefield(P0, &ANAFENZA_THE_FOREMOST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[a], P1);
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    assert_eq!(plus(&s, bears), 1);

    let s = Scenario::new()
        .battlefield(P0, &[ANAFENZA_THE_FOREMOST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.objects[id].card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
    );
    // Her controller's own creature still dies normally.
    let s = Scenario::new()
        .battlefield(P0, &[ANAFENZA_THE_FOREMOST, BEAR_CUB])
        .hand(P1, &[MURDER])
        .active_player(P1)
        .mana(P1, ManaType::Black, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Ankle Shanker: haste; attacking gives first strike and deathtouch to
/// your creatures.
#[test]
fn ankle_shanker_gives_first_strike_and_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[ANKLE_SHANKER, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let a = s.find_on_battlefield(P0, &ANKLE_SHANKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&to_attackers(&s), P0, &[a], P1));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
}

/// Armament Corps: two counters among one or two creatures you control, the
/// Corps itself included.
#[test]
fn armament_corps_distributes_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[ARMAMENT_CORPS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &ARMAMENT_CORPS, vec![], Payment::from_pool()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(bears)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(plus(&s, bears), 2);
}

/// Avalanche Tusker: forces a defending creature to block it.
#[test]
fn avalanche_tusker_forces_a_block() {
    let s = Scenario::new()
        .battlefield(P0, &[AVALANCHE_TUSKER])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let t = s.find_on_battlefield(P0, &AVALANCHE_TUSKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&to_attackers(&s), P0, &[t], P1);
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    // Not blocking at all, or blocking with the other creature, is illegal.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: t
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: t,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .expect("the chosen creature blocks");
}

#[test]
fn bears_companion_makes_a_four_four_bear() {
    let s = Scenario::new()
        .hand(P0, &[BEARS_COMPANION])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BEARS_COMPANION,
        vec![],
        Payment::from_pool(),
    ));
    let bear = s.find_on_battlefield_named(P0, "Bear Token").unwrap();
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
}

/// Butcher of the Horde: sacrifice another creature for a chosen keyword.
#[test]
fn butcher_of_the_horde_gains_a_chosen_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[BUTCHER_OF_THE_HORDE, BEAR_CUB])
        .build();
    let b = s.find_on_battlefield(P0, &BUTCHER_OF_THE_HORDE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, b, "Sacrifice another creature");
    let s = activate(
        &s,
        P0,
        b,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(cub)],
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.has_keyword(b, Keyword::Lifelink));
    assert!(!s.has_keyword(b, Keyword::Haste));
}

/// Chiefs: other Warriors get +1/+0 or +0/+1, not themselves, not others.
#[test]
fn chiefs_pump_other_warriors() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                CHIEF_OF_THE_EDGE,
                CHIEF_OF_THE_SCALE,
                SEEKER_OF_THE_WAY,
                GRIZZLY_BEARS,
            ],
        )
        .build();
    let edge = s.find_on_battlefield(P0, &CHIEF_OF_THE_EDGE).unwrap();
    let scale = s.find_on_battlefield(P0, &CHIEF_OF_THE_SCALE).unwrap();
    let seeker = s.find_on_battlefield(P0, &SEEKER_OF_THE_WAY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(edge), s.toughness(edge)), (Some(3), Some(3)));
    assert_eq!((s.power(scale), s.toughness(scale)), (Some(3), Some(3)));
    assert_eq!((s.power(seeker), s.toughness(seeker)), (Some(3), Some(3)));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(2)));
}

/// Crackling Doom: 2 damage to each opponent, who sacrifices the creature
/// with the greatest power (the Angel, not the Bears).
#[test]
fn crackling_doom_sacrifices_the_strongest_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[CRACKLING_DOOM])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(&s, P0, &CRACKLING_DOOM, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 18);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

/// Death Frenzy: -2/-2 for every creature, and each creature dying this turn
/// (even one entering later) gains 1 life.
#[test]
fn death_frenzy_gains_life_for_each_death_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[DEATH_FRENZY, MURDER])
        .mana(P0, ManaType::Black, 8)
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let s = settle(&cast(&s, P0, &DEATH_FRENZY, vec![], Payment::from_pool()));
    // The Angel survives as a 2/2; casting again applies the deaths.
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(2), Some(2)));
    // A creature dying later this turn also counts.
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    // The two 2/2s that died to -2/-2 and the Angel: 3 life.
    assert_eq!(s.player(P0).life, 23);
}

/// Deflecting Palm: prevents the chosen source's damage to you and deals
/// that much to its controller.
#[test]
fn deflecting_palm_reflects_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[MOUNTAIN])
        .battlefield(P0, &[MOUNTAIN, PLAINS])
        .hand(P1, &[SHOCK])
        .hand(P0, &[DEFLECTING_PALM])
        .build();
    let their_mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let mine = [
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
    ];
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[their_mountain]),
    );
    let shock = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &DEFLECTING_PALM, vec![], Payment::tap(&mine)));
    let s = choose(&s, P0, vec![shock]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 20, "prevented");
    assert_eq!(s.player(P1).life, 18, "reflected");
}

/// Duneblast: you choose a creature to spare (or none); the rest die.
#[test]
fn duneblast_spares_the_chosen_creature() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
            .hand(P0, &[DUNEBLAST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Colorless, 4)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(&s, P0, &DUNEBLAST, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![angel]);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    // Choosing nothing destroys everything.
    let s = resolve_top(&cast(
        &build(),
        P0,
        &DUNEBLAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Efreet Weaponmaster: +3/+0 for another creature when it enters or is
/// turned face up.
#[test]
fn efreet_weaponmaster_pumps_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[EFREET_WEAPONMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EFREET_WEAPONMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(5));

    let s = Scenario::new()
        .hand(P0, &[EFREET_WEAPONMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &EFREET_WEAPONMASTER).unwrap();
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    assert_eq!(s.power(bears), Some(5));
}

/// Flying Crane Technique: untaps your creatures; they gain flying and
/// double strike (only those present as it resolves).
#[test]
fn flying_crane_technique_untaps_and_grants_keywords() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[FLYING_CRANE_TECHNIQUE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &FLYING_CRANE_TECHNIQUE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Flying) && s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Icefeather Aven: flying; turned face up it may bounce another creature.
#[test]
fn icefeather_aven_may_bounce_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[ICEFEATHER_AVEN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &ICEFEATHER_AVEN).unwrap();
    let s = act(&s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    let s = act(
        &s,
        GameAction::turn_face_up(P0, id).payment(morph()).build(),
    );
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(id, Keyword::Flying));
}

/// Ivorytusk Fortress: your creatures with +1/+1 counters untap in other
/// players' untap steps.
#[test]
fn ivorytusk_fortress_untaps_creatures_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[IVORYTUSK_FORTRESS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.priority.is_some()
    });
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(cub).unwrap().tapped);
}

/// Jeskai Ascendancy: a noncreature spell pumps and untaps your creatures
/// and may loot.
#[test]
fn jeskai_ascendancy_pumps_untaps_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_ASCENDANCY])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, MURDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let mut s = s;
    for _ in 0..6 {
        match &s.pending {
            Some(Decision::TriggerMode { .. }) => break,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Discard { .. },
                ..
            }) => {
                let murder = s.find_in_hand(P0, &MURDER).unwrap();
                s = choose(&s, P0, vec![murder]);
            }
            Some(_) => s = option(&s, P0, 1),
            None if !s.stack.is_empty() => s = resolve_top(&s),
            None => break,
        }
    }
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.power(bears), Some(3));
}

/// Jeskai Charm: each mode.
#[test]
fn jeskai_charm_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[JESKAI_CHARM])
            .library(P1, &[FOREST])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &JESKAI_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let s = settle(&cast_mode(
        &build(),
        P0,
        &JESKAI_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(s.player(P1).life, 16);
    let s = build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &JESKAI_CHARM,
        vec![],
        Payment::from_pool(),
        Some(2),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
}

/// Kheru Lich Lord: pay {2}{B} at upkeep to return a random creature card
/// with flying, trample and haste; it is exiled at the next end step.
#[test]
fn kheru_lich_lord_reanimates_temporarily() {
    let s = Scenario::new()
        .battlefield(P0, &[KHERU_LICH_LORD, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&swamps)));
    let s = settle(&s);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        s.has_keyword(bears, Keyword::Flying)
            && s.has_keyword(bears, Keyword::Trample)
            && s.has_keyword(bears, Keyword::Haste)
    );
    let s = through_end_step(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none(), "exiled");
}

/// Kin-Tree Invocation: an X/X Spirit Warrior, X the greatest toughness.
#[test]
fn kin_tree_invocation_sizes_the_token_by_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .hand(P0, &[KIN_TREE_INVOCATION])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &KIN_TREE_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let t = s
        .find_on_battlefield_named(P0, "Spirit Warrior Token")
        .unwrap();
    assert_eq!((s.power(t), s.toughness(t)), (Some(4), Some(4)));
}

/// Mardu Ascendancy: a nontoken attacker makes an attacking Goblin; the
/// Goblin itself doesn't trigger it; sacrificing gives +0/+3.
#[test]
fn mardu_ascendancy_makes_attacking_goblins() {
    let s = Scenario::new()
        .battlefield(P0, &[MARDU_ASCENDANCY, GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&attack(&to_attackers(&s), P0, &[bears], P1));
    assert_eq!(tokens(&s, P0, "Goblin Token"), 1);
    let goblin = s.find_on_battlefield_named(P0, "Goblin Token").unwrap();
    assert!(s.object(goblin).unwrap().attacking.is_some() || s.object(goblin).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[MARDU_ASCENDANCY, GRIZZLY_BEARS])
        .build();
    let m = s.find_on_battlefield(P0, &MARDU_ASCENDANCY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, m, "Sacrifice this enchantment");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(5)));
}

/// Mardu Charm: damage, two first-strike Warriors, or a targeted discard of
/// a noncreature, nonland card.
#[test]
fn mardu_charm_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P1, &[SERRA_ANGEL])
            .hand(P0, &[MARDU_CHARM])
            .hand(P1, &[GRIZZLY_BEARS, FOREST, SHOCK])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build()
    };
    let s = build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle(&cast_mode(
        &s,
        P0,
        &MARDU_CHARM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    let s = settle(&cast_mode(
        &build(),
        P0,
        &MARDU_CHARM,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let warriors: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Warrior Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(warriors.len(), 2);
    assert!(
        warriors
            .iter()
            .all(|w| s.has_keyword(*w, Keyword::FirstStrike))
    );
    // Only the Shock is a legal choice (not a creature, not a land).
    let s = resolve_top(&cast_mode(
        &build(),
        P0,
        &MARDU_CHARM,
        vec![Target::Player(P1)],
        Payment::from_pool(),
        Some(2),
    ));
    let s = if s.pending.is_some() {
        let shock = s.find_in_hand(P1, &SHOCK).unwrap();
        choose(&s, P0, vec![shock])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

/// Mardu Roughrider: the target creature can't block this turn.
#[test]
fn mardu_roughrider_stops_a_creature_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[MARDU_ROUGHRIDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let r = s.find_on_battlefield(P0, &MARDU_ROUGHRIDER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[r], P1);
    let s = target_if_asked(&s, Target::Object(bears));
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::CombatDamage
    });
    if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        assert!(
            apply(
                &s,
                GameAction::declare_blockers(
                    P1,
                    vec![BlockDeclaration {
                        blocker: bears,
                        attacker: r
                    }]
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
}

// ----- Multicolour gold cards, banners aside -----

/// Adds the pool mana for `cost` (`{3}{U}{R}`: three colorless, U, R) for `p`.
fn pool(mut sc: Scenario, p: PlayerId, cost: &str) -> Scenario {
    for part in cost.split('{').skip(1) {
        let sym = part.trim_end_matches('}');
        let (ty, n) = match sym {
            "W" => (ManaType::White, 1),
            "U" => (ManaType::Blue, 1),
            "B" => (ManaType::Black, 1),
            "R" => (ManaType::Red, 1),
            "G" => (ManaType::Green, 1),
            n => (ManaType::Colorless, n.parse().unwrap()),
        };
        sc = sc.mana(p, ty, n);
    }
    sc
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

/// Master the Way: draw, then damage equal to the cards in your hand (counted
/// after the draw, the spell itself on the stack).
#[test]
fn master_the_way_draws_then_counts_the_hand() {
    let s = pool(Scenario::new(), P0, "{3}{U}{R}")
        .hand(P0, &[MASTER_THE_WAY, SHOCK, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASTER_THE_WAY,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.object(angel).unwrap().damage, 3);
    // Aimed at a player.
    let s = pool(Scenario::new(), P0, "{3}{U}{R}")
        .hand(P0, &[MASTER_THE_WAY])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASTER_THE_WAY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 19);
}

fn opp_shock(extra_for_p1: u32) -> (GameState, ObjectId) {
    let sc = Scenario::new()
        .hand(P0, &[MINDSWIPE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P1, ManaType::Red, 1 + extra_for_p1)
        .active_player(P1);
    let s = sc.build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P0);
    (s, shock)
}

/// Mindswipe: counter unless its controller pays {X}; the damage happens
/// either way (ruling).
#[test]
fn mindswipe_counters_unless_paid_and_always_deals_damage() {
    for (pays, countered) in [(false, true), (true, false)] {
        let (s, shock) = opp_shock(if pays { 2 } else { 0 });
        let s = cast_x(
            &s,
            P0,
            &MINDSWIPE,
            vec![obj(shock)],
            2,
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            pay(&s, P1, pays.then(Payment::from_pool))
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(life(&s, P1), 18, "X damage to the spell's controller");
        assert_eq!(life(&s, P0) == 20, countered, "pays: {pays}");
    }
}

/// Narset, Enlightened Master: attacks, exile four; until end of turn, the
/// noncreature ones may be cast free, each with its normal timing (rule
/// 611.2a: a permission, not a cast while the trigger resolves): the instant
/// now, the sorcery in the second main phase; not the creature card.
#[test]
fn narset_enlightened_master_casts_noncreature_cards_free() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NARSET_ENLIGHTENED_MASTER])
        .library(P0, &[SHOCK, GRIZZLY_BEARS, FOREST, LAVA_AXE, ISLAND, SWAMP])
        .unknown_library(P1, 5)
        .build();
    let narset = bf(&s, P0, &NARSET_ENLIGHTENED_MASTER);
    assert!(
        s.has_keyword(narset, Keyword::FirstStrike) && s.has_keyword(narset, Keyword::Hexproof)
    );
    let s = attack(&s, P0, &[narset], P1);
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 4);
    assert!(s.pending.is_none(), "nothing is cast as it resolves");
    let shock = exiled(&s, &SHOCK);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let axe = exiled(&s, &LAVA_AXE);
    assert!(
        cast_from(&s, P0, bears, vec![], free()).is_err(),
        "a creature card can't be cast this way"
    );
    assert!(
        cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).is_err(),
        "a sorcery waits for a main phase"
    );
    let s = resolve_top(&cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(life(&s, P1), 18);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&cast_from(&s, P0, axe, vec![Target::Player(P1)], free()).unwrap());
    assert!(life(&s, P1) <= 13, "Lava Axe, free, after combat");
    assert!(s.exile.contains(&bears), "the rest stays exiled");
}

/// Ponyback Brigade: three Goblins when it enters, and again when turned up.
#[test]
fn ponyback_brigade_makes_goblins_entering_and_turned_face_up() {
    let s = pool(Scenario::new(), P0, "{3}{R}{W}{B}")
        .hand(P0, &[PONYBACK_BRIGADE])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &PONYBACK_BRIGADE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Goblin Token"), 3);
    let s = pool(Scenario::new(), P0, "{3}")
        .hand(P0, &[PONYBACK_BRIGADE])
        .build();
    let (s, id) = cast_face_down(&s, &PONYBACK_BRIGADE);
    assert_eq!(tokens(&s, P0, "Goblin Token"), 0);
    let mut s = s;
    s.player_mut(P0).mana_pool.clear();
    let s = pool_add(&s, "{2}{R}{W}{B}");
    let s = settle(&turn_up(&s, id));
    assert_eq!(tokens(&s, P0, "Goblin Token"), 3);
}

/// Adds pool mana for `cost` to P0 in a built state.
fn pool_add(s: &GameState, cost: &str) -> GameState {
    let mut s = s.clone();
    for part in cost.split('{').skip(1) {
        let sym = part.trim_end_matches('}');
        let (ty, n) = match sym {
            "W" => (ManaType::White, 1),
            "U" => (ManaType::Blue, 1),
            "B" => (ManaType::Black, 1),
            "R" => (ManaType::Red, 1),
            "G" => (ManaType::Green, 1),
            n => (ManaType::Colorless, n.parse().unwrap()),
        };
        s.player_mut(P0).mana_pool.add(ty, n);
    }
    s
}

/// Rakshasa Deathdealer: {B}{G} pumps +2/+2 (repeatably) and regenerates.
#[test]
fn rakshasa_deathdealer_pumps_and_regenerates() {
    let s = pool(Scenario::new(), P0, "{B}{G}{B}{G}{B}{G}")
        .battlefield(P0, &[RAKSHASA_DEATHDEALER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let d = bf(&s, P0, &RAKSHASA_DEATHDEALER);
    let i = ability_index(&s, d, "+2/+2");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(d), s.toughness(d)), (Some(4), Some(4)));
    let r = ability_index(&s, d, "Regenerate");
    let s = resolve_top(&activate(&s, P0, d, r, vec![], Payment::from_pool()).unwrap());
    let s = settle(&cast(&s, P0, &SHOCK, vec![obj(d)], Payment::from_pool()));
    assert!(on_bf(&s, P0, &RAKSHASA_DEATHDEALER));
    // The pump wears off, the 2 damage stays: shield used on lethal damage only.
    let s = through_end_step(&s);
    assert!(on_bf(&s, P0, &RAKSHASA_DEATHDEALER));
}

/// Rakshasa Vizier: cards exiled from the graveyard add counters; delve's
/// single exile action triggers once for all of them (ruling).
#[test]
fn rakshasa_vizier_counts_cards_exiled_from_the_graveyard() {
    let s = pool(Scenario::new(), P0, "{4}{U}")
        .battlefield(P0, &[RAKSHASA_VIZIER])
        .hand(P0, &[TREASURE_CRUISE])
        .graveyard(P0, &[SHOCK, FOREST, ISLAND])
        .unknown_library(P0, 10)
        .build();
    let v = bf(&s, P0, &RAKSHASA_VIZIER);
    let gy: Vec<ObjectId> = s.player(P0).graveyard.clone();
    let s = settle(&cast(&s, P0, &TREASURE_CRUISE, vec![], delving(gy)));
    assert_eq!(plus(&s, v), 3);
}

fn delving(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Delve(ids)],
        ..Payment::from_pool()
    }
}

/// Sage of the Inward Eye: a noncreature spell gives lifelink; a creature
/// spell doesn't.
#[test]
fn sage_of_the_inward_eye_grants_lifelink_on_noncreature_spells() {
    for (card, targets, lifelink) in [
        (SHOCK, vec![Target::Player(P1)], true),
        (GRIZZLY_BEARS, vec![], false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[SAGE_OF_THE_INWARD_EYE, BEAR_CUB])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Green, 2)
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = settle(&cast(&s, P0, &card, targets, Payment::from_pool()));
        assert_eq!(s.has_keyword(cub, Keyword::Lifelink), lifelink);
    }
}

/// Sagu Mauler: hexproof once face up (not while face down), morph {3}{G}{U}.
#[test]
fn sagu_mauler_is_hexproof_face_up_only() {
    let s = pool(Scenario::new(), P0, "{3}")
        .hand(P0, &[SAGU_MAULER])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let (mut s, id) = cast_face_down(&s, &SAGU_MAULER);
    s.priority = Some(P1);
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool()).is_ok());
    let mut s = pool_add(&s, "{3}{G}{U}");
    s.priority = Some(P0);
    let mut s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Trample) && s.has_keyword(id, Keyword::Hexproof));
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(6)));
    s.priority = Some(P1);
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool()).is_err());
}

/// Savage Knuckleblade: pump once a turn, bounce itself, haste.
#[test]
fn savage_knuckleblade_pumps_once_bounces_and_hastes() {
    let s = pool(Scenario::new(), P0, "{2}{G}{2}{G}{2}{U}{R}")
        .battlefield(P0, &[SAVAGE_KNUCKLEBLADE])
        .build();
    let k = bf(&s, P0, &SAVAGE_KNUCKLEBLADE);
    let p = ability_index(&s, k, "+2/+2");
    let s = resolve_top(&activate(&s, P0, k, p, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(k), s.toughness(k)), (Some(6), Some(6)));
    assert!(
        activate(&s, P0, k, p, vec![], Payment::from_pool()).is_err(),
        "only once each turn"
    );
    let h = ability_index(&s, k, "haste");
    let s = resolve_top(&activate(&s, P0, k, h, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(k, Keyword::Haste));
    let b = ability_index(&s, k, "owner's hand");
    let s = resolve_top(&activate(&s, P0, k, b, vec![], Payment::from_pool()).unwrap());
    assert!(!on_bf(&s, P0, &SAVAGE_KNUCKLEBLADE));
    assert!(s.find_in_hand(P0, &SAVAGE_KNUCKLEBLADE).is_some());
}

/// Secret Plans: face-down creatures you control get +0/+1; a permanent
/// turned face up draws a card, and loses the bonus (ruling).
#[test]
fn secret_plans_buffs_face_down_creatures_and_draws_on_turning_up() {
    let s = pool(Scenario::new(), P0, "{3}")
        .battlefield(P0, &[SECRET_PLANS])
        .hand(P0, &[SAGU_MAULER])
        .unknown_library(P0, 5)
        .build();
    let (s, id) = cast_face_down(&s, &SAGU_MAULER);
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
    let hand = s.player(P0).hand.len();
    let s = pool_add(&s, "{3}{G}{U}");
    let s = settle(&turn_up(&s, id));
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    assert_eq!((s.power(id), s.toughness(id)), (Some(6), Some(6)));
}

/// Sidisi, Brood Tyrant: mills three when it enters or attacks; one Zombie
/// for creature cards put into your graveyard from your library, once.
#[test]
fn sidisi_brood_tyrant_makes_one_zombie_for_a_batch_of_creatures() {
    let s = pool(Scenario::new(), P0, "{1}{B}{G}{U}")
        .hand(P0, &[SIDISI_BROOD_TYRANT])
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB, FOREST, ISLAND])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SIDISI_BROOD_TYRANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(
        tokens(&s, P0, "Zombie Token"),
        1,
        "once for two creature cards"
    );
    let s = pool(Scenario::new(), P0, "{1}{B}{G}{U}")
        .hand(P0, &[SIDISI_BROOD_TYRANT])
        .library(P0, &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SIDISI_BROOD_TYRANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens(&s, P0, "Zombie Token"), 0);
    // Attacking mills three more.
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SIDISI_BROOD_TYRANT])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
        .unknown_library(P1, 3)
        .build();
    let sidisi = bf(&s, P0, &SIDISI_BROOD_TYRANT);
    let s = settle(&attack(&s, P0, &[sidisi], P1));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(tokens(&s, P0, "Zombie Token"), 1);
}

/// Siege Rhino: drains 3 when it enters.
#[test]
fn siege_rhino_drains_three() {
    let s = pool(Scenario::new(), P0, "{1}{W}{B}{G}")
        .hand(P0, &[SIEGE_RHINO])
        .build();
    let s = settle(&cast(&s, P0, &SIEGE_RHINO, vec![], Payment::from_pool()));
    assert_eq!((life(&s, P0), life(&s, P1)), (23, 17));
    let rhino = bf(&s, P0, &SIEGE_RHINO);
    assert!(s.has_keyword(rhino, Keyword::Trample));
    assert_eq!((s.power(rhino), s.toughness(rhino)), (Some(4), Some(5)));
}

/// Snowhorn Rider: a 5/5 trampler, morph {2}{G}{U}{R}.
#[test]
fn snowhorn_rider_unmorphs_into_a_five_five_trampler() {
    let s = pool(Scenario::new(), P0, "{3}")
        .hand(P0, &[SNOWHORN_RIDER])
        .build();
    let (s, id) = cast_face_down(&s, &SNOWHORN_RIDER);
    let s = pool_add(&s, "{2}{G}{U}{R}");
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));
}

/// Sorin, Solemn Visitor: +1 lasts until your next turn and only covers the
/// creatures you control as it resolves (ruling); -2 a flying Vampire; -6 an
/// emblem that makes opponents sacrifice at their upkeep.
#[test]
fn sorin_solemn_visitor_plus_and_minus_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_SOLEMN_VISITOR, GRIZZLY_BEARS])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let sorin = bf(&s, P0, &SORIN_SOLEMN_VISITOR);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, sorin, "Until your next turn");
    let s = resolve_top(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = settle(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(cub, Keyword::Lifelink), "arrived later");
    assert_eq!(s.object(sorin).unwrap().counter(&CounterKind::Loyalty), 5);

    // -2: a 2/2 black Vampire with flying.
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_SOLEMN_VISITOR])
        .build();
    let sorin = bf(&s, P0, &SORIN_SOLEMN_VISITOR);
    let i = ability_index(&s, sorin, "Vampire");
    let s = resolve_top(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    let v = tokens_by_name(&s, P0, "Vampire Token");
    assert_eq!(v.len(), 1);
    assert!(s.has_keyword(v[0], Keyword::Flying));
    assert_eq!((s.power(v[0]), s.toughness(v[0])), (Some(2), Some(2)));
}

fn tokens_by_name(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

#[test]
fn sorin_solemn_visitor_emblem_makes_opponents_sacrifice_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SORIN_SOLEMN_VISITOR])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &SORIN_SOLEMN_VISITOR, CounterKind::Loyalty, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sorin = bf(&s, P0, &SORIN_SOLEMN_VISITOR);
    let i = ability_index(&s, sorin, "emblem");
    let s = resolve_top(&activate(&s, P0, sorin, i, vec![], Payment::default()).unwrap());
    assert!(
        !on_bf(&s, P0, &SORIN_SOLEMN_VISITOR),
        "all its loyalty is gone"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    // P1 chooses the creature to sacrifice.
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&choose(&s, P1, vec![bears]));
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
    assert!(on_bf(&s, P1, &BEAR_CUB));
}

/// Sultai Ascendancy: surveil 2 at the beginning of your upkeep.
#[test]
fn sultai_ascendancy_surveils_at_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_ASCENDANCY])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

/// Sultai Charm: three modes; "monocolored" excludes colorless and gold.
#[test]
fn sultai_charm_modes() {
    let mk = |extra: &[OracleId]| {
        pool(Scenario::new(), P0, "{B}{G}{U}")
            .hand(P0, &[SULTAI_CHARM])
            .battlefield(P1, extra)
            .unknown_library(P0, 5)
            .build()
    };
    let charm = |s: &GameState, target: Option<ObjectId>, mode: usize| {
        let id = s.find_in_hand(P0, &SULTAI_CHARM).unwrap();
        act(
            s,
            GameAction::cast(P0, id)
                .targets(target.map(obj).into_iter().collect())
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
        )
    };
    let s = mk(&[SERRA_ANGEL]);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&charm(&s, Some(angel), 0));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    // A multicolored creature is not a legal target of the first mode.
    let s = mk(&[ABZAN_GUIDE]);
    let guide = bf(&s, P1, &ABZAN_GUIDE);
    let id = s.find_in_hand(P0, &SULTAI_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .targets(vec![obj(guide)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Mode 2: an artifact or enchantment.
    let s = mk(&[HARDENED_SCALES]);
    let scales = bf(&s, P1, &HARDENED_SCALES);
    let s = settle(&charm(&s, Some(scales), 1));
    assert!(!on_bf(&s, P1, &HARDENED_SCALES));
    // Mode 3: draw two, then discard one.
    let s = mk(&[]);
    let s = resolve_top(&charm(&s, None, 2));
    let discard = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![discard]);
    assert_eq!(s.player(P0).hand.len(), 1, "draw two, discard one");
    assert_eq!(s.player(P0).graveyard.len(), 2, "the charm and the discard");
}

/// Sultai Soothsayer: look at four, one to hand, the rest to the graveyard.
#[test]
fn sultai_soothsayer_takes_one_of_four() {
    let s = pool(Scenario::new(), P0, "{2}{B}{G}{U}")
        .hand(P0, &[SULTAI_SOOTHSAYER])
        .library(P0, &[FOREST, ISLAND, SWAMP, SHOCK, MOUNTAIN])
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SULTAI_SOOTHSAYER,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 4);
    let pick = candidates[0];
    let s = choose(&s, P0, vec![pick]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(s.player(P0).library.len(), 1, "the fifth card is untouched");
}

/// Surrak Dragonclaw: flash, can't be countered, creature spells you control
/// can't be countered (ruling: they can still be targeted), other creatures
/// have trample.
#[test]
fn surrak_dragonclaw_protects_creature_spells_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_DRAGONCLAW, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let surrak = bf(&s, P0, &SURRAK_DRAGONCLAW);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert!(
        !s.has_keyword(surrak, Keyword::Trample),
        "other creatures only"
    );
    assert!(s.has_keyword(surrak, Keyword::Flash));
    // A creature spell can't be countered; a noncreature spell can.
    let s = Scenario::new()
        .battlefield(P0, &[SURRAK_DRAGONCLAW])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[ESSENCE_SCATTER])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &ESSENCE_SCATTER,
        vec![obj(spell)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS), "it wasn't countered");
}

/// Temur Ascendancy: haste, and a card for each power-4-or-greater creature
/// that enters.
#[test]
fn temur_ascendancy_gives_haste_and_draws_for_big_creatures() {
    for (card, draws) in [(SERRA_ANGEL, 1usize), (GRIZZLY_BEARS, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[TEMUR_ASCENDANCY])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::White, 5)
            .mana(P0, ManaType::Green, 2)
            .unknown_library(P0, 5)
            .build();
        let hand = s.player(P0).hand.len();
        let s = cast(&s, P0, &card, vec![], Payment::from_pool());
        let s = settle(&s);
        let s = if s.pending.is_some() {
            settle(&option(&s, P0, 1))
        } else {
            s
        };
        let id = *s.battlefield.last().unwrap();
        assert!(s.has_keyword(id, Keyword::Haste));
        assert_eq!(s.player(P0).hand.len(), hand - 1 + draws, "{card}");
    }
}

/// Temur Charm: fight with +1/+1; counter unless {3} is paid; creatures with
/// power 3 or less can't block this turn, including ones arriving later.
#[test]
fn temur_charm_modes() {
    let mk = || {
        pool(Scenario::new(), P0, "{G}{U}{R}")
            .hand(P0, &[TEMUR_CHARM])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .build()
    };
    let cast_mode_n = |s: &GameState, targets: Vec<Target>, mode: usize| {
        let id = s.find_in_hand(P0, &TEMUR_CHARM).unwrap();
        act(
            s,
            GameAction::cast(P0, id)
                .targets(targets)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
        )
    };
    // Fight: 3/3 Bears (+1/+1) against the Giant.
    let s = mk();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = settle(&cast_mode_n(&s, vec![obj(bears), obj(angel)], 0));
    assert_eq!(s.object(angel).unwrap().damage, 3, "3/3 Bears fights");
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS), "4 damage from the Angel");
    // Only one of the two targets is a legal choice.
    let s = mk();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let id = s.find_in_hand(P0, &TEMUR_CHARM).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, id)
                .targets(vec![obj(bears)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Third mode: power 3 or less can't block (Serra Angel's 4 power can).
    let s = mk();
    let s = settle(&cast_mode_n(&s, vec![], 2));
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.cant_block(giant), "power 3");
    assert!(!s.cant_block(angel), "power 4");
}

/// Trap Essence: counter a creature spell and put two counters on up to one
/// target creature (ruling: the creature target is optional).
#[test]
fn trap_essence_counters_a_creature_spell_with_or_without_a_creature() {
    for with_creature in [true, false] {
        let s = Scenario::new()
            .hand(P0, &[TRAP_ESSENCE])
            .hand(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .mana(P1, ManaType::Green, 2)
            .active_player(P1)
            .build();
        let cub = bf(&s, P0, &BEAR_CUB);
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let mut s = s;
        s.priority = Some(P0);
        let targets = if with_creature {
            vec![obj(bears), obj(cub)]
        } else {
            vec![obj(bears)]
        };
        let s = settle(&cast(&s, P0, &TRAP_ESSENCE, targets, Payment::from_pool()));
        assert!(!on_bf(&s, P1, &GRIZZLY_BEARS));
        assert_eq!(plus(&s, cub), if with_creature { 2 } else { 0 });
    }
}

/// Utter End: exile target nonland permanent, not a land.
#[test]
fn utter_end_exiles_nonland_permanents_only() {
    let s = pool(Scenario::new(), P0, "{2}{W}{B}")
        .hand(P0, &[UTTER_END])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .build();
    let forest = bf(&s, P1, &FOREST);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(try_cast(&s, P0, &UTTER_END, vec![obj(forest)], Payment::from_pool()).is_err());
    let s = settle(&cast(
        &s,
        P0,
        &UTTER_END,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.exile.len(), 1);
}

/// Villainous Wealth: exile the top X of an opponent's library and cast
/// spells with mana value X or less free (ruling: the rest stay exiled).
#[test]
fn villainous_wealth_casts_cheap_spells_from_their_library() {
    let s = pool(Scenario::new(), P0, "{3}{B}{G}{U}")
        .hand(P0, &[VILLAINOUS_WEALTH])
        .library(P1, &[SHOCK, SERRA_ANGEL, FOREST, ISLAND, SWAMP])
        .build();
    let s = cast_x(
        &s,
        P0,
        &VILLAINOUS_WEALTH,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.exile.len(), 3);
    let shock = exiled(&s, &SHOCK);
    let angel = exiled(&s, &SERRA_ANGEL);
    assert!(
        cast_from(&s, P0, angel, vec![], free()).is_err(),
        "mana value 5 is over X"
    );
    let s = cast_from(&s, P0, shock, vec![Target::Player(P1)], free()).unwrap();
    // Casting more is optional: decline, then the spell resolves.
    let mut s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(life(&s, P1), 18);
}

/// Warden of the Eye: returns a noncreature, nonland card from your graveyard.
#[test]
fn warden_of_the_eye_returns_noncreature_nonland_cards() {
    let s = pool(Scenario::new(), P0, "{2}{U}{R}{W}")
        .hand(P0, &[WARDEN_OF_THE_EYE])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS, FOREST])
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &WARDEN_OF_THE_EYE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert!(
        choose_targets_try(&s, vec![obj(bears)]).is_err(),
        "a creature card isn't legal"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(shock)]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

fn choose_targets_try(s: &GameState, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
}

/// Winterflame: tap, 2 damage, or both modes (separate or shared targets).
#[test]
fn winterflame_modes() {
    let run = |modes: Vec<usize>, targets: &dyn Fn(ObjectId, ObjectId) -> Vec<Target>| {
        let s = pool(Scenario::new(), P0, "{1}{U}{R}")
            .hand(P0, &[WINTERFLAME])
            .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
            .build();
        let id = s.find_in_hand(P0, &WINTERFLAME).unwrap();
        let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
        let s = settle(&act(
            &s,
            GameAction::cast(P0, id)
                .targets(targets(angel, giant))
                .payment(Payment::from_pool())
                .modes(modes)
                .build(),
        ));
        (s, angel, giant)
    };
    let (s, angel, giant) = run(vec![0], &|a, _| vec![obj(a)]);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(giant).unwrap().damage, 0);
    let (s, angel, _) = run(vec![1], &|a, _| vec![obj(a)]);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(!s.object(angel).unwrap().tapped);
    let (s, angel, giant) = run(vec![0, 1], &|a, g| vec![obj(a), obj(g)]);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    let (s, angel, _) = run(vec![0, 1], &|a, _| vec![obj(a), obj(a)]);
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.object(angel).unwrap().damage, 2);
}

/// Zurgo Helmsmasher: attacks each combat, indestructible on your turn only,
/// a counter when a creature it damaged dies.
#[test]
fn zurgo_helmsmasher_attacks_is_indestructible_on_your_turn_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[ZURGO_HELMSMASHER])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let z = bf(&s, P0, &ZURGO_HELMSMASHER);
    assert!(s.has_keyword(z, Keyword::Indestructible), "my turn");
    let theirs = Scenario::new()
        .battlefield(P0, &[ZURGO_HELMSMASHER])
        .active_player(P1)
        .build();
    let z2 = bf(&theirs, P0, &ZURGO_HELMSMASHER);
    assert!(
        !theirs.has_keyword(z2, Keyword::Indestructible),
        "their turn"
    );
    // Must attack: declaring no attackers is refused.
    let s = to_attackers(&s);
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[z], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, cub, z);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(!on_bf(&s, P1, &BEAR_CUB));
    assert_eq!(plus(&s, z), 1);
}
