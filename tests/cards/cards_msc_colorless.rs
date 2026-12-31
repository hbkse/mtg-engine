//! Behaviour tests for the colorless Marvel Super Heroes Commander (MSC)
//! cards, each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// A 2/2 creature with these subtypes that no card has.
fn colorless_creature(name: &str, subtypes: &[&str]) -> CardDefinition {
    let id = OracleId::new(format!("test-colorless-{name}"));
    CardDefinition::creature(id, name, "{2}", subtypes, 2, 2)
}

fn colorless_hero() -> CardDefinition {
    colorless_creature("Test Hero", &["Human", "Hero"])
}

fn colorless_id(name: &str) -> OracleId {
    OracleId::new(format!("test-colorless-{name}"))
}

fn colorless_hero_id() -> OracleId {
    colorless_id("Test Hero")
}

/// How many permanents with this name `player` controls.
fn colorless_named(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            let n = s.characteristics(*id).unwrap().name;
            n == name || n == format!("{name} Token")
        })
        .collect()
}

fn colorless_mode(s: &GameState, mode: usize) -> GameState {
    assert!(
        matches!(&s.pending, Some(Decision::TriggerMode { available, .. }) if available.contains(&mode)),
        "{:?}",
        s.pending
    );
    option(s, P0, mode)
}

fn colorless_modes(s: &GameState) -> Vec<usize> {
    match &s.pending {
        Some(Decision::TriggerMode { available, .. }) => available.clone(),
        other => panic!("{other:?}"),
    }
}

/// P0's Vehicle `vehicle` crewed by `crew`, resolved.
fn colorless_crew(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = resolve_top(&activate(s, P0, vehicle, i, vec![], tapping(crew)).unwrap());
    assert!(s.characteristics(vehicle).unwrap().is_creature());
    s
}

fn colorless_choose_err(s: &GameState, objects: Vec<ObjectId>) -> bool {
    let choice = GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    apply(s, choice, &ApplyFlags::NONE).is_err()
}

fn colorless_target_err(s: &GameState, targets: Vec<Target>) -> bool {
    let choice = GameAction::ChooseTargets {
        player: P0,
        targets,
    };
    apply(s, choice, &ApplyFlags::NONE).is_err()
}

fn colorless_equip_quality(s: &GameState, equipment: ObjectId) -> usize {
    s.abilities_of(equipment)
        .iter()
        .position(|a| matches!(a, Ability::EquipQuality { .. }))
        .unwrap()
}

fn colorless_equip(s: &GameState, equipment: ObjectId) -> usize {
    s.abilities_of(equipment)
        .iter()
        .position(|a| matches!(a, Ability::Equip(_)))
        .unwrap()
}

fn colorless_mana_ability(s: &GameState, source: ObjectId, nth: usize) -> usize {
    s.abilities_of(source)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(a) if a.mana_ability))
        .map(|(i, _)| i)
        .nth(nth)
        .unwrap()
}

// ----- Avengers Quinjet -------------------------------------------------------

#[test]
fn avengers_quinjet_puts_a_hero_from_hand_or_returns_one() {
    let base = plenty(Scenario::new(), P0)
        .hand(P0, &[AVENGERS_QUINJET, GRIZZLY_BEARS])
        .card_in_hand(P0, colorless_hero())
        .card_in_graveyard(P0, colorless_creature("Dead Hero", &["Hero"]))
        .graveyard(P0, &[BEAR_CUB])
        .build();
    let s = play(&base, P0, &AVENGERS_QUINJET, vec![]);
    assert_eq!(colorless_modes(&s), [0, 1]);

    // The first mode: a Hero creature card from hand, not another creature.
    let first = resolve_top(&colorless_mode(&s, 0));
    let bears = first.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let hero = first.find_in_hand(P0, &colorless_hero_id()).unwrap();
    assert!(colorless_choose_err(&first, vec![bears]), "not a Hero");
    let put = choose(&first, P0, vec![hero]);
    assert!(put.find_on_battlefield(P0, &colorless_hero_id()).is_some());
    // "You may."
    let kept = choose(&first, P0, vec![]);
    assert!(kept.find_in_hand(P0, &colorless_hero_id()).is_some());
    assert!(kept.pending.is_none());

    // The second: target Hero creature card in your graveyard.
    let second = colorless_mode(&s, 1);
    let dead = second
        .find_in_graveyard(P0, &colorless_id("Dead Hero"))
        .unwrap();
    let cub = second.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(colorless_target_err(&second, vec![Target::Object(cub)]));
    let back = resolve_top(&choose_targets(&second, P0, vec![Target::Object(dead)]));
    assert!(back.find_in_hand(P0, &colorless_id("Dead Hero")).is_some());
}

#[test]
fn avengers_quinjet_triggers_as_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[AVENGERS_QUINJET, HILL_GIANT])
        .card_in_hand(P0, colorless_hero())
        .card_in_graveyard(P0, colorless_creature("Dead Hero", &["Hero"]))
        .build();
    let jet = bf(&s, P0, &AVENGERS_QUINJET);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = colorless_crew(&s, jet, &[giant]);
    assert_eq!(pt(&s, jet), (4, 4));
    let s = attack(&to_declare_attackers(&s), P0, &[jet], P1);
    let s = resolve_top(&colorless_mode(&s, 0));
    let hero = s.find_in_hand(P0, &colorless_hero_id()).unwrap();
    let s = choose(&s, P0, vec![hero]);
    assert!(s.find_on_battlefield(P0, &colorless_hero_id()).is_some());
}

// ----- Daily Bugle Newspaper --------------------------------------------------

#[test]
fn daily_bugle_newspaper_loots_and_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P0, &[DAILY_BUGLE_NEWSPAPER])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = use_ability(&s, P0, &DAILY_BUGLE_NEWSPAPER, "Draw a card", vec![]).unwrap();
    let s = resolve_top(&s);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(colorless_named(&s, P0, "Treasure").len(), 1);
    assert!(s.object(bf(&s, P0, &DAILY_BUGLE_NEWSPAPER)).unwrap().tapped);
}

// ----- Doom's Time Platform ---------------------------------------------------

#[test]
fn dooms_time_platform_suspends_a_card_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMS_TIME_PLATFORM, BEAR_CUB, HILL_GIANT])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[SHOCK])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = to_declare_attackers(&s);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    // Once for the attack, however many attack.
    let s = attack(&s, P0, &[cub, giant], P1);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(colorless_target_err(&s, vec![Target::Object(forest)]));
    assert!(colorless_target_err(&s, vec![Target::Object(shock)]));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    assert_eq!(s.stack.len(), 1);
    let mut s = resolve_top(&s);
    let time = CounterKind::time();
    assert_eq!(
        s.object(exiled(&s, &GRIZZLY_BEARS)).unwrap().counter(&time),
        2
    );
    // Its owner's next two upkeeps: a counter each, then cast free with haste.
    for left in [1, 0] {
        s = advance_until(&s, |s| {
            s.turn.step == Step::Upkeep && s.turn.active_player == P0 && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        if left == 1 {
            let card = exiled(&s, &GRIZZLY_BEARS);
            assert_eq!(s.object(card).unwrap().counter(&time), 1);
            s = advance_until(&s, |s| s.turn.step == Step::Draw);
        }
    }
    let s = resolve_top(&s);
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// A card with suspend of its own gets the two counters too, not its own
/// number.
#[test]
fn dooms_time_platform_exiles_a_card_with_suspend() {
    let s = Scenario::new()
        .battlefield(P0, &[DOOMS_TIME_PLATFORM, BEAR_CUB])
        .graveyard(P0, &[PETRIFIED_PLATING])
        .build();
    let s = to_declare_attackers(&s);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[cub], P1);
    let plating = s.find_in_graveyard(P0, &PETRIFIED_PLATING).unwrap();
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(plating)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let card = exiled(&s, &PETRIFIED_PLATING);
    assert_eq!(s.object(card).unwrap().counter(&CounterKind::time()), 2);
    let suspends = s
        .abilities_of(card)
        .iter()
        .filter(|a| matches!(a, Ability::Suspend(_)))
        .count();
    assert_eq!(suspends, 1, "it already has suspend");
}

// ----- Fogwell's Gym ----------------------------------------------------------

#[test]
fn fogwells_gym_hurts_for_red_and_rummages() {
    let s = Scenario::new()
        .battlefield(P0, &[FOGWELLS_GYM])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let gym = bf(&s, P0, &FOGWELLS_GYM);
    let tapped = activate(&s, P0, gym, 0, vec![], Payment::default()).unwrap();
    assert_eq!(tapped.player(P0).life, 19);
    assert_eq!(tapped.player(P0).mana_pool.get(ManaType::Red), 2);

    let i = ability_index(&s, gym, "Discard a card");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(&s, P0, gym, i, vec![], Payment::from_pool()).is_err(),
        "a card must be discarded"
    );
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(bears)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, gym, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Galactus, Devourer of Worlds -------------------------------------------

#[test]
fn galactus_exiles_a_permanent_as_it_enters() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[GALACTUS_DEVOURER_OF_WORLDS])
        .battlefield(P1, &[DARKSTEEL_INGOT, FOREST])
        .build();
    let s = play(&s, P0, &GALACTUS_DEVOURER_OF_WORLDS, vec![]);
    let galactus = bf(&s, P0, &GALACTUS_DEVOURER_OF_WORLDS);
    assert_eq!(pt(&s, galactus), (12, 12));
    // Any permanent, even itself; not "up to one".
    assert!(colorless_target_err(&s, vec![]));
    let ingot = bf(&s, P1, &DARKSTEEL_INGOT);
    let gone = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ingot)]));
    assert_eq!(exiled_owned_by(&gone, P1).len(), 1);
    let itself = resolve_top(&choose_targets(&s, P0, vec![Target::Object(galactus)]));
    assert_eq!(exiled_owned_by(&itself, P0).len(), 1);
}

#[test]
fn galactus_must_attack_unless_silver_surfer_is_there() {
    let alone = Scenario::new()
        .battlefield(P0, &[GALACTUS_DEVOURER_OF_WORLDS, BEAR_CUB])
        .battlefield(P1, &[SILVER_SURFER_GALACTUSS_HERALD])
        .build();
    let s = to_declare_attackers(&alone);
    let galactus = bf(&s, P0, &GALACTUS_DEVOURER_OF_WORLDS);
    let cub = bf(&s, P0, &BEAR_CUB);
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[cub], P1).is_err());
    assert!(try_declare_attack(&s, P0, &[galactus], P1).is_ok());

    let with = Scenario::new()
        .battlefield(
            P0,
            &[GALACTUS_DEVOURER_OF_WORLDS, SILVER_SURFER_GALACTUSS_HERALD],
        )
        .build();
    let s = to_declare_attackers(&with);
    assert!(try_declare_attack(&s, P0, &[], P1).is_ok());
}

// ----- H.E.R.B.I.E., Lovable Robot --------------------------------------------

#[test]
fn herbie_surveils_after_a_noncreature_spell() {
    let base = plenty(Scenario::new(), P0)
        .battlefield(P0, &[H_E_R_B_I_E_LOVABLE_ROBOT])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .library(P0, &[FOREST, FOREST])
        .build();
    let combat = |s: &GameState| {
        advance_until(s, |s| {
            !s.stack.is_empty() || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = play(&base, P0, &SHOCK, vec![Target::Player(P1)]);
    let s = combat(&s);
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    // A creature spell doesn't count, nor does no spell.
    let s = combat(&play(&base, P0, &GRIZZLY_BEARS, vec![]));
    assert!(s.stack.is_empty());
    assert!(combat(&base).stack.is_empty());
}

#[test]
fn herbie_filters_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[H_E_R_B_I_E_LOVABLE_ROBOT])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let herbie = bf(&s, P0, &H_E_R_B_I_E_LOVABLE_ROBOT);
    let c = colorless_mana_ability(&s, herbie, 0);
    let any = colorless_mana_ability(&s, herbie, 1);
    let one = activate(&s, P0, herbie, c, vec![], Payment::default()).unwrap();
    assert_eq!(one.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let blue =
        activate_for_mana(&s, P0, herbie, any, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

// ----- Hulkbuster Armor -------------------------------------------------------

#[test]
fn hulkbuster_armor_makes_a_nine_nine_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &HULKBUSTER_ARMOR, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    // Rule 613.4: the base is set, then the counter applies.
    assert_eq!(pt(&s, cub), (10, 10));
    assert!(s.has_keyword(cub, Keyword::Flying));
}

#[test]
fn hulkbuster_armor_equips_a_hero_for_less() {
    let s = Scenario::new()
        .battlefield(P0, &[HULKBUSTER_ARMOR, BEAR_CUB])
        .permanent(P0, colorless_hero())
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let armor = bf(&s, P0, &HULKBUSTER_ARMOR);
    let cub = bf(&s, P0, &BEAR_CUB);
    let hero = bf(&s, P0, &colorless_hero_id());
    let quality = colorless_equip_quality(&s, armor);
    let equip = colorless_equip(&s, armor);
    let at = |i, id| {
        activate(
            &s,
            P0,
            armor,
            i,
            vec![Target::Object(id)],
            Payment::from_pool(),
        )
    };
    assert!(at(quality, cub).is_err(), "not a Hero");
    let on_hero = resolve_top(&at(quality, hero).unwrap());
    assert_eq!(pt(&on_hero, hero), (9, 9));
    assert_eq!(on_hero.player(P0).mana_pool.get(ManaType::Colorless), 3);
    let on_cub = resolve_top(&at(equip, cub).unwrap());
    assert_eq!(pt(&on_cub, cub), (9, 9));
    assert_eq!(on_cub.player(P0).mana_pool.get(ManaType::Colorless), 0);
}

// ----- Iron Suitcase ----------------------------------------------------------

#[test]
fn iron_suitcase_scries_and_becomes_a_construct() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[IRON_SUITCASE])
        .library(P0, &[FOREST, LIGHTNING_BOLT, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &IRON_SUITCASE, vec![]));
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert_eq!(*s.player(P0).library.last().unwrap(), top);
    let case = bf(&s, P0, &IRON_SUITCASE);
    let s = resolve_top(&use_ability(&s, P0, &IRON_SUITCASE, "3/3", vec![]).unwrap());
    let c = s.characteristics(case).unwrap();
    assert!(c.is_creature() && c.has_subtype("Construct"));
    assert_eq!(pt(&s, case), (3, 3));
    assert!(s.has_keyword(case, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.characteristics(case).unwrap().is_creature());
    assert!(!s.has_keyword(case, Keyword::Flying));
}

// ----- Jocasta, Automaton Avenger ---------------------------------------------

/// Without a commander (this isn't a Commander game) neither ability
/// triggers, whatever attacks and deals damage.
#[test]
fn jocasta_needs_a_commander() {
    let s = Scenario::new()
        .battlefield(P0, &[JOCASTA_AUTOMATON_AVENGER, BEAR_CUB])
        .graveyard(P0, &[JOCASTA_AUTOMATON_AVENGER])
        .build();
    let jocasta = bf(&s, P0, &JOCASTA_AUTOMATON_AVENGER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&to_declare_attackers(&s), P0, &[jocasta, cub], P1);
    assert!(s.stack.is_empty());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(pt(&s, jocasta), (2, 2));
    assert!(
        s.find_in_graveyard(P0, &JOCASTA_AUTOMATON_AVENGER)
            .is_some()
    );
}

// ----- Kimoyo Beads -----------------------------------------------------------

#[test]
fn kimoyo_beads_uses_each_bead_once() {
    let s = Scenario::new()
        .battlefield(P0, &[KIMOYO_BEADS])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let beads = bf(&s, P0, &KIMOYO_BEADS);
    let next = |s: &GameState| {
        advance_until(s, |s| {
            matches!(s.pending, Some(Decision::TriggerMode { .. }))
        })
    };
    let s = next(&s);
    assert_eq!((s.turn.number, s.turn.step), (1, Step::End));
    assert_eq!(colorless_modes(&s), [0, 1, 2]);
    let s = resolve_top(&colorless_mode(&s, 0));
    assert_eq!(s.player(P0).hand.len(), 1);
    // Two turns later, on your end step only.
    let s = next(&s);
    assert_eq!(s.turn.number, 3);
    assert_eq!(colorless_modes(&s), [1, 2]);
    let s = resolve_top(&colorless_mode(&s, 1));
    let soldiers = colorless_named(&s, P0, "Soldier");
    assert_eq!(soldiers.len(), 2);
    assert_eq!(pt(&s, soldiers[0]), (1, 1));
    // Only the Prime Bead is left (chosen with or without asking).
    let s = advance_until(&s, |s| s.turn.number == 5 && s.turn.step == Step::End);
    let s = if matches!(s.pending, Some(Decision::TriggerMode { .. })) {
        assert_eq!(colorless_modes(&s), [2]);
        colorless_mode(&s, 2)
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // Rule 400.7: a new object, with every mode unchosen.
    assert_ne!(bf(&s, P0, &KIMOYO_BEADS), beads);
    let s = next(&s);
    assert_eq!(s.turn.number, 7);
    assert_eq!(colorless_modes(&s), [0, 1, 2]);
}

/// Once every bead has been chosen the ability does nothing (603.3c); an
/// artifact that left before the Prime Bead resolves isn't returned.
#[test]
fn kimoyo_beads_prime_bead_after_it_left() {
    let s = Scenario::new()
        .battlefield(P0, &[KIMOYO_BEADS])
        .hand(P0, &[SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() && s.turn.step == Step::End);
    let s = colorless_mode(&s, 2);
    let beads = bf(&s, P0, &KIMOYO_BEADS);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(beads)],
        Payment::tap(&lands),
    );
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &KIMOYO_BEADS).is_none());
    assert!(s.find_in_graveyard(P0, &KIMOYO_BEADS).is_some());
}

// ----- Machine Man, Model X-51 ------------------------------------------------

#[test]
fn machine_man_grows_and_flies_with_noncreature_spells() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MACHINE_MAN_MODEL_X_51])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let man = bf(&s, P0, &MACHINE_MAN_MODEL_X_51);
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert_eq!(pt(&s, man), (2, 3));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, man), (3, 4));
    assert!(s.has_keyword(man, Keyword::Flying));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(pt(&s, man), (3, 4), "the counter stays");
    assert!(!s.has_keyword(man, Keyword::Flying));
}

// ----- Molecule Man -----------------------------------------------------------

fn colorless_molecule_draw(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[MOLECULE_MAN])
        .library(P0, &[top.clone(), CRAW_WURM])
        .unknown_library(P0, 5)
        .hand(P0, &[DIVINATION])
        .build();
    advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PrecombatMain
    })
}

#[test]
fn molecule_man_gives_miracle_to_the_first_card_drawn() {
    let s = colorless_molecule_draw(&CRAW_WURM);
    let wurm = match &s.pending {
        Some(Decision::Miracle { card, cost, .. }) => {
            assert_eq!(cost.to_string(), "{0}");
            *card
        }
        other => panic!("{other:?}"),
    };
    // Not revealed: it stays in hand.
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &CRAW_WURM).is_some());
    assert!(kept.stack.is_empty());
    let s = resolve_top(&option(&s, P0, 1));
    let miracle = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::default()
    };
    let s = resolve_top(&cast_from(&s, P0, wurm, vec![], miracle).unwrap());
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

/// A land doesn't have it, nor a second card drawn in the turn.
#[test]
fn molecule_man_leaves_lands_and_later_draws() {
    let s = colorless_molecule_draw(&FOREST);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    assert!(s.pending.is_none());
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[MOLECULE_MAN])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, CRAW_WURM, FOREST])
        .build();
    let s = play(&s, P0, &DIVINATION, vec![]);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &CRAW_WURM).is_some());
}

// ----- N'Yami-Class Mother Ship -----------------------------------------------

fn colorless_mother_ship_hits(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[NYAMI_CLASS_MOTHER_SHIP, HILL_GIANT])
        .library(P0, &[top.clone(), GRIZZLY_BEARS])
        .build();
    let ship = bf(&s, P0, &NYAMI_CLASS_MOTHER_SHIP);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = hit_unblocked(&colorless_crew(&s, ship, &[giant]), ship);
    assert_eq!(s.player(P1).life, 15);
    resolve_top(&s)
}

#[test]
fn nyami_class_mother_ship_puts_a_permanent_card_or_draws_it() {
    let s = colorless_mother_ship_hits(&FOREST);
    let forest = s.player(P0).library[0];
    let put = choose(&s, P0, vec![forest]);
    assert!(put.find_on_battlefield(P0, &FOREST).is_some());
    let hand = choose(&s, P0, vec![]);
    assert!(hand.find_in_hand(P0, &FOREST).is_some());
    // Not a permanent card: into your hand.
    let s = colorless_mother_ship_hits(&SHOCK);
    let s = if s.pending.is_some() {
        let top = s.player(P0).library[0];
        assert!(colorless_choose_err(&s, vec![top]));
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Negative Zone Portal ---------------------------------------------------

/// The portal used on every card in P1's graveyard (untapped with Voltaic
/// Keys), P0 in their main phase.
fn colorless_portal(seed: u64, cards: &[OracleId]) -> GameState {
    let mut s = plenty(plenty(Scenario::new(), P0), P0)
        .seed(seed)
        .battlefield(P0, &[NEGATIVE_ZONE_PORTAL])
        .battlefield(P0, &vec![VOLTAIC_KEY; cards.len()])
        .graveyard(P1, cards)
        .graveyard(P0, &[HILL_GIANT])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let portal = bf(&s, P0, &NEGATIVE_ZONE_PORTAL);
    let i = ability_index(&s, portal, "Exile target card");
    let mine = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let pay = Payment::from_pool;
    assert!(activate(&s, P0, portal, i, vec![Target::Object(mine)], pay()).is_err());
    let keys = s.find_all_on_battlefield(P0, &VOLTAIC_KEY);
    for key in keys {
        let card = s.player(P1).graveyard[0];
        s = resolve_top(&activate(&s, P0, portal, i, vec![Target::Object(card)], pay()).unwrap());
        let untap = ability_index(&s, key, "Untap target artifact");
        let at = vec![Target::Object(portal)];
        s = resolve_top(&activate(&s, P0, key, untap, at, pay()).unwrap());
    }
    s
}

fn colorless_portal_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep)
}

#[test]
fn negative_zone_portal_draws_for_creature_cards() {
    let s = colorless_portal(1, &[GRIZZLY_BEARS, SHOCK]);
    assert_eq!(exiled_owned_by(&s, P1).len(), 2);
    assert_eq!(s.player(P0).hand.len(), 1, "only for the creature card");
}

#[test]
fn negative_zone_portal_flips_with_four_creature_cards() {
    // Three creature cards and another card aren't enough.
    let s = colorless_portal(1, &[GRIZZLY_BEARS, SHOCK, BEAR_CUB, CRAW_WURM]);
    assert!(colorless_portal_upkeep(&s).stack.is_empty());

    let four = [GRIZZLY_BEARS, SHOCK, BEAR_CUB, CRAW_WURM, SERRA_ANGEL];
    let (mut won, mut lost) = (0, 0);
    let mut returned = std::collections::BTreeSet::new();
    for seed in 0..16 {
        let s = colorless_portal_upkeep(&colorless_portal(seed, &four));
        assert_eq!(s.stack.len(), 1);
        let hand = s.player(P1).hand.len();
        let s = resolve_top(&s);
        if s.find_on_battlefield(P0, &NEGATIVE_ZONE_PORTAL).is_some() {
            won += 1;
            assert_eq!(exiled_owned_by(&s, P1).len(), 5);
            assert_eq!(s.player(P1).hand.len(), hand);
        } else {
            lost += 1;
            assert_eq!(exiled_owned_by(&s, P1).len(), 4);
            // To its owner's hand.
            assert_eq!(s.player(P1).hand.len(), hand + 1);
            let card = *s.player(P1).hand.last().unwrap();
            returned.insert(s.object(card).unwrap().card.name.clone());
        }
    }
    assert!(won > 0 && lost > 0, "{won} won, {lost} lost");
    assert!(returned.len() > 1, "at random: {returned:?}");
}

// ----- Panther Habit ----------------------------------------------------------

#[test]
fn panther_habit_turns_damage_into_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, GRIZZLY_BEARS])
        .attached(P0, &PANTHER_HABIT, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(cub)]);
    assert_eq!(pt(&s, cub), (5, 5));
    assert_eq!(s.object(cub).unwrap().damage, 0);
    // Not another creature.
    let s = play(&s, P0, &SHOCK, vec![Target::Object(bears)]);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn panther_habit_prevents_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PANTHER_HABIT, P0, &BEAR_CUB)
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&to_declare_attackers(&s), P0, &[cub], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, cub);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(pt(&s, cub), (5, 5));
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

// ----- Panther Robot ----------------------------------------------------------

#[test]
fn panther_robot_costs_less_for_each_artifact() {
    let with = |mana| {
        Scenario::new()
            .battlefield(P0, &[ORNITHOPTER, SOL_RING, VOLTAIC_KEY, FOREST])
            .battlefield(P1, &[SOL_RING])
            .hand(P0, &[PANTHER_ROBOT])
            .mana(P0, ManaType::Colorless, mana)
            .build()
    };
    let pay = Payment::from_pool;
    assert!(try_cast(&with(6), P0, &PANTHER_ROBOT, vec![], pay()).is_err());
    let s = play(&with(7), P0, &PANTHER_ROBOT, vec![]);
    let robot = bf(&s, P0, &PANTHER_ROBOT);
    assert_eq!(pt(&s, robot), (8, 8));
    assert!(s.has_keyword(robot, Keyword::Reach) && s.has_keyword(robot, Keyword::Trample));
}

// ----- Shuri's Fabricator -----------------------------------------------------

#[test]
fn shuris_fabricator_makes_vibranium_and_returns_artifacts() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SHURIS_FABRICATOR, SHATTER])
        .graveyard(P0, &[SOL_RING, SHOCK])
        .graveyard(P1, &[ORNITHOPTER])
        .build();
    let s = resolve_top(&play(&s, P0, &SHURIS_FABRICATOR, vec![]));
    let vibranium = colorless_named(&s, P0, "Vibranium");
    assert_eq!(vibranium.len(), 2);
    for v in vibranium {
        assert!(s.object(v).unwrap().tapped);
        assert!(s.has_keyword(v, Keyword::Indestructible));
    }
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let theirs = s.find_in_graveyard(P1, &ORNITHOPTER).unwrap();
    let at = |s: &GameState, id| {
        use_ability(
            s,
            P0,
            &SHURIS_FABRICATOR,
            "Return target",
            vec![Target::Object(id)],
        )
    };
    assert!(at(&s, shock).is_err());
    assert!(at(&s, theirs).is_err());
    let s = resolve_top(&at(&s, ring).unwrap());
    let ring = bf(&s, P0, &SOL_RING);
    assert_eq!(s.object(ring).unwrap().counter(&CounterKind::finality()), 1);
    assert!(!s.object(ring).unwrap().tapped);
    // Rule 122.1h: destroyed, it's exiled instead.
    let s = play(&s, P0, &SHATTER, vec![Target::Object(ring)]);
    assert!(s.find_in_graveyard(P0, &SOL_RING).is_none());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

#[test]
fn shuris_fabricator_works_only_as_a_sorcery() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .battlefield(P0, &[SHURIS_FABRICATOR])
        .graveyard(P0, &[SOL_RING])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let ring = vec![Target::Object(s.find_in_graveyard(P0, &SOL_RING).unwrap())];
    assert!(use_ability(&s, P0, &SHURIS_FABRICATOR, "Return target", ring).is_err());
}

// ----- Silver Surfer, Galactus's Herald ---------------------------------------

#[test]
fn silver_surfer_finds_galactus() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[SILVER_SURFER_GALACTUSS_HERALD])
        .library(P0, &[FOREST, GALACTUS_DEVOURER_OF_WORLDS, FOREST])
        .build();
    let s = resolve_top(&play(&s, P0, &SILVER_SURFER_GALACTUSS_HERALD, vec![]));
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).library.len(), 3);
    let s = option(&s, P0, 1);
    let galactus = find_in_library(&s, P0, &GALACTUS_DEVOURER_OF_WORLDS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert!(colorless_choose_err(&s, vec![forest]));
    let s = choose(&s, P0, vec![galactus]);
    assert!(s.find_in_hand(P0, &GALACTUS_DEVOURER_OF_WORLDS).is_some());
}

/// The target must attack that player through the end of your next turn, not
/// after it; an opponent's creature can't attack its own controller.
#[test]
fn silver_surfer_makes_a_creature_attack_that_player() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVER_SURFER_GALACTUSS_HERALD, BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let surfer = bf(&s, P0, &SILVER_SURFER_GALACTUSS_HERALD);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    // The trigger's target is asked for before anyone has priority.
    let hit = attack(&to_declare_attackers(&s), P0, &[surfer], P1);
    let hit = advance_until(&hit, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(hit.player(P1).life, 16);
    let attackers = |s: &GameState, turn| {
        advance_until(s, |s| {
            s.turn.number == turn && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        })
    };
    let s = resolve_top(&choose_targets(&hit, P0, vec![Target::Object(cub)]));
    let theirs = attackers(&s, 2);
    assert!(try_declare_attack(&theirs, P1, &[], P0).is_ok());
    let mine = attackers(&s, 3);
    assert!(try_declare_attack(&mine, P0, &[], P1).is_err());
    let attacked = try_declare_attack(&mine, P0, &[cub], P1).unwrap();
    let later = attackers(&attacked, 5);
    assert!(try_declare_attack(&later, P0, &[], P1).is_ok());

    // Their own creature: nothing asked of it.
    let s = resolve_top(&choose_targets(&hit, P0, vec![Target::Object(giant)]));
    let theirs = attackers(&s, 2);
    assert!(try_declare_attack(&theirs, P1, &[], P0).is_ok());
}

// ----- Swordsman's Steel ------------------------------------------------------

#[test]
fn swordsmans_steel_counts_your_equipment() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[LEONIN_SCIMITAR, BEAR_CUB, SOL_RING])
        .battlefield(P1, &[LEONIN_SCIMITAR])
        .hand(P0, &[SWORDSMANS_STEEL, SHATTER])
        .unknown_library(P0, 5)
        .build();
    let s = resolve_top(&play(&s, P0, &SWORDSMANS_STEEL, vec![]));
    assert_eq!(s.player(P0).hand.len(), 3, "two drawn, and Shatter");
    let steel = bf(&s, P0, &SWORDSMANS_STEEL);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = colorless_equip(&s, steel);
    let at = vec![Target::Object(cub)];
    let s = resolve_top(&activate(&s, P0, steel, i, at, Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, cub), (6, 6));
    let scimitar = bf(&s, P0, &LEONIN_SCIMITAR);
    let s = play(&s, P0, &SHATTER, vec![Target::Object(scimitar)]);
    assert_eq!(pt(&s, cub), (4, 4));
}

// ----- Team Transmitter -------------------------------------------------------

#[test]
fn team_transmitter_gains_life_for_heroes() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[TEAM_TRANSMITTER])
        .card_in_hand(P0, colorless_hero())
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(s.stack.is_empty());
    let s = resolve_stack(&play(&s, P0, &colorless_hero_id(), vec![]));
    assert_eq!(s.player(P0).life, 21);
    let t = bf(&s, P0, &TEAM_TRANSMITTER);
    let i = colorless_mana_ability(&s, t, 0);
    let before = s.player(P0).mana_pool.get(ManaType::Green);
    let s = activate_for_mana(&s, P0, t, i, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), before + 1);
}

// ----- The Fantasticar --------------------------------------------------------

/// P0 casts Shock at P1; the Fantasticar's triggers answered with
/// `creature` and `sacrifice`, everything resolved.
fn colorless_fantasticar_shock(s: &GameState, creature: bool, sacrifice: bool) -> GameState {
    let at = vec![Target::Player(P1)];
    let mut s = resolve_stack(&cast(s, P0, &SHOCK, at, Payment::from_pool()));
    while s.pending.is_some() {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Sacrifice { .. },
                ..
            }) => {
                let car = bf(&s, P0, &THE_FANTASTICAR);
                choose(&s, P0, if sacrifice { vec![car] } else { vec![] })
            }
            _ => option(&s, P0, usize::from(creature)),
        };
        s = resolve_stack(&s);
    }
    s
}

fn colorless_fantasticar() -> GameState {
    plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FANTASTICAR])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, SHOCK, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build()
}

#[test]
fn fantasticar_becomes_a_creature_until_end_of_turn() {
    let s = colorless_fantasticar();
    let car = bf(&s, P0, &THE_FANTASTICAR);
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(bears.stack.is_empty(), "a creature spell");
    let no = colorless_fantasticar_shock(&s, false, false);
    assert!(!no.characteristics(car).unwrap().is_creature());
    let s = colorless_fantasticar_shock(&s, true, false);
    assert!(s.characteristics(car).unwrap().is_creature());
    assert_eq!(pt(&s, car), (4, 4));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!s.characteristics(car).unwrap().is_creature());
}

#[test]
fn fantasticar_splits_on_the_fourth_noncreature_spell() {
    let mut s = play(&colorless_fantasticar(), P0, &GRIZZLY_BEARS, vec![]);
    for _ in 0..3 {
        s = colorless_fantasticar_shock(&s, false, true);
        assert!(s.find_on_battlefield(P0, &THE_FANTASTICAR).is_some());
    }
    // Declined, and the fifth spell doesn't offer it again.
    let kept = colorless_fantasticar_shock(&s, false, false);
    let kept = colorless_fantasticar_shock(&kept, false, true);
    assert!(kept.find_on_battlefield(P0, &THE_FANTASTICAR).is_some());
    assert!(colorless_named(&kept, P0, "Construct").is_empty());

    let s = colorless_fantasticar_shock(&s, false, true);
    assert!(s.find_in_graveyard(P0, &THE_FANTASTICAR).is_some());
    let constructs = colorless_named(&s, P0, "Construct");
    assert_eq!(constructs.len(), 4);
    assert_eq!(pt(&s, constructs[0]), (4, 4));
    assert!(s.has_keyword(constructs[0], Keyword::Flying));
    assert!(s.has_keyword(constructs[0], Keyword::Haste));
}

// ----- The Great Mound --------------------------------------------------------

#[test]
fn great_mound_mines_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_GREAT_MOUND])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let token = resolve_top(&use_ability(&s, P0, &THE_GREAT_MOUND, "Vibranium", vec![]).unwrap());
    let vibranium = colorless_named(&token, P0, "Vibranium");
    assert_eq!(vibranium.len(), 1);
    assert!(token.object(vibranium[0]).unwrap().tapped);
    assert_eq!(token.player(P0).mana_pool.get(ManaType::Colorless), 3);
    let card = resolve_top(&use_ability(&s, P0, &THE_GREAT_MOUND, "Draw a card", vec![]).unwrap());
    assert_eq!(card.player(P0).hand.len(), 1);
}

// ----- The Thanos-Copter ------------------------------------------------------

#[test]
fn thanos_copter_animates_vehicles_and_draws() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[AVENGERS_QUINJET, SOL_RING])
        .battlefield(P1, &[AVENGERS_QUINJET])
        .hand(P0, &[THE_THANOS_COPTER])
        .unknown_library(P0, 8)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(&play(&s, P0, &THE_THANOS_COPTER, vec![]));
    let copter = bf(&s, P0, &THE_THANOS_COPTER);
    let jet = bf(&s, P0, &AVENGERS_QUINJET);
    let theirs = bf(&s, P1, &AVENGERS_QUINJET);
    let ring = bf(&s, P0, &SOL_RING);
    let creature = |s: &GameState, id| s.characteristics(id).unwrap().is_creature();
    assert!(creature(&s, copter) && creature(&s, jet));
    assert!(!creature(&s, theirs) && !creature(&s, ring));
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[copter, jet], P1);
    // The Quinjet's own trigger: nothing to put onto the battlefield.
    let s = if s.pending.is_some() {
        colorless_mode(&s, 0)
    } else {
        s
    };
    let s = resolve_stack(&s);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 11);
    // Once for each Vehicle.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!creature(&s, copter) && !creature(&s, jet));
}

// ----- Tri-Sentinel, Act of Vengeance -----------------------------------------

#[test]
fn tri_sentinel_shoots_an_opponents_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRI_SENTINEL_ACT_OF_VENGEANCE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = play(&s, P0, &TRI_SENTINEL_ACT_OF_VENGEANCE, vec![]);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(colorless_target_err(&s, vec![Target::Object(cub)]));
    let none = resolve_stack(&choose_targets(&s, P0, vec![]));
    assert!(none.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
}

#[test]
fn tri_sentinel_unearths() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[TRI_SENTINEL_ACT_OF_VENGEANCE])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &TRI_SENTINEL_ACT_OF_VENGEANCE,
        "Unearth",
        Payment::from_pool(),
    );
    let sentinel = bf(&s, P0, &TRI_SENTINEL_ACT_OF_VENGEANCE);
    assert!(s.has_keyword(sentinel, Keyword::Haste));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield(P0, &TRI_SENTINEL_ACT_OF_VENGEANCE)
            .is_none()
    );
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
}

// ----- Ultron, Machine Overlord -----------------------------------------------

#[test]
fn ultron_leads_robots_and_constructs() {
    let both = colorless_creature("Both", &["Robot", "Construct"]);
    let s = Scenario::new()
        .battlefield(P0, &[ULTRON_MACHINE_OVERLORD, BEAR_CUB])
        .permanent(P0, colorless_creature("Robot", &["Robot"]))
        .permanent(P0, colorless_creature("Construct", &["Construct"]))
        .permanent(P0, both)
        .permanent(P1, colorless_creature("Robot", &["Robot"]))
        .build();
    let of = |p, name| pt(&s, bf(&s, p, &colorless_id(name)));
    assert_eq!(of(P0, "Robot"), (4, 4));
    assert_eq!(of(P0, "Construct"), (4, 4));
    assert_eq!(of(P0, "Both"), (4, 4), "once");
    assert_eq!(of(P1, "Robot"), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
    assert_eq!(pt(&s, bf(&s, P0, &ULTRON_MACHINE_OVERLORD)), (4, 4));
}

// ----- Unstable Molecule Suit -------------------------------------------------

#[test]
fn unstable_molecule_suit_equips_for_four_without_a_commander() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[UNSTABLE_MOLECULE_SUIT, BEAR_CUB])
        .build();
    let suit = bf(&s, P0, &UNSTABLE_MOLECULE_SUIT);
    let cub = bf(&s, P0, &BEAR_CUB);
    let at = |i| {
        activate(
            &s,
            P0,
            suit,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
    };
    assert!(at(colorless_equip_quality(&s, suit)).is_err());
    let s = resolve_top(&at(colorless_equip(&s, suit)).unwrap());
    assert_eq!(pt(&s, cub), (4, 4));
    assert!(s.has_keyword(cub, Keyword::Indestructible));
}

// ----- Vibranium Mining Mech --------------------------------------------------

#[test]
fn vibranium_mining_mech_mines_as_it_enters_and_attacks() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VIBRANIUM_MINING_MECH])
        .build();
    let s = resolve_top(&play(&s, P0, &VIBRANIUM_MINING_MECH, vec![]));
    let vibranium = colorless_named(&s, P0, "Vibranium");
    assert_eq!(vibranium.len(), 1);
    assert!(s.object(vibranium[0]).unwrap().tapped);

    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[VIBRANIUM_MINING_MECH, BEAR_CUB])
        .build();
    let mech = bf(&s, P0, &VIBRANIUM_MINING_MECH);
    // Pumped before it's crewed: the bonus counts all turn.
    let s = resolve_top(&use_ability(&s, P0, &VIBRANIUM_MINING_MECH, "+1/+0", vec![]).unwrap());
    let s = colorless_crew(&s, mech, &[bf(&s, P0, &BEAR_CUB)]);
    let s = resolve_top(&use_ability(&s, P0, &VIBRANIUM_MINING_MECH, "+1/+0", vec![]).unwrap());
    assert_eq!(pt(&s, mech), (8, 6));
    let s = attack(&to_declare_attackers(&s), P0, &[mech], P1);
    let s = resolve_top(&s);
    assert_eq!(colorless_named(&s, P0, "Vibranium").len(), 1);
}

// ----- Vibranium Strike Gauntlets ---------------------------------------------

#[test]
fn vibranium_strike_gauntlets_attach_as_they_enter() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VIBRANIUM_STRIKE_GAUNTLETS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &VIBRANIUM_STRIKE_GAUNTLETS, vec![]);
    let s = if s.pending.is_some() {
        assert!(colorless_target_err(&s, vec![Target::Object(giant)]));
        choose_targets(&s, P0, vec![Target::Object(cub)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(pt(&s, cub), (5, 2));
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = resolve_stack(&hit_unblocked(&s, cub));
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn vibranium_strike_gauntlets_have_flash() {
    let s = plenty(Scenario::new(), P0)
        .active_player(P1)
        .hand(P0, &[VIBRANIUM_STRIKE_GAUNTLETS])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &VIBRANIUM_STRIKE_GAUNTLETS, vec![]);
    assert!(
        s.find_on_battlefield(P0, &VIBRANIUM_STRIKE_GAUNTLETS)
            .is_some()
    );
    // With no creature you control there's no target.
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Victor Mancha, Runaway -------------------------------------------------

fn colorless_victor(target: &OracleId) -> GameState {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[VICTOR_MANCHA_RUNAWAY, UNSUMMON])
        .graveyard(P0, &[HILL_GIANT, FOREST])
        .graveyard(P1, &[SHOCK])
        .build();
    let s = play(&s, P0, &VICTOR_MANCHA_RUNAWAY, vec![]);
    let theirs = s.find_in_graveyard(P1, &SHOCK).unwrap();
    assert!(colorless_target_err(&s, vec![Target::Object(theirs)]));
    let card = s.find_in_graveyard(P0, target).unwrap();
    choose_targets(&s, P0, vec![Target::Object(card)])
}

fn colorless_unsummon_victor(s: &GameState) -> GameState {
    let victor = bf(s, P0, &VICTOR_MANCHA_RUNAWAY);
    play(s, P0, &UNSUMMON, vec![Target::Object(victor)])
}

#[test]
fn victor_mancha_lets_you_play_the_exiled_card() {
    let s = resolve_top(&colorless_victor(&HILL_GIANT));
    let giant = exiled(&s, &HILL_GIANT);
    // Not free.
    assert!(cast_from(&s, P0, giant, vec![], free()).is_err());
    let cast = cast_from(&s, P0, giant, vec![], Payment::from_pool()).unwrap();
    assert!(
        resolve_top(&cast)
            .find_on_battlefield(P0, &HILL_GIANT)
            .is_some()
    );
    // Only while you control Victor Mancha.
    let gone = colorless_unsummon_victor(&s);
    let giant = exiled(&gone, &HILL_GIANT);
    assert!(cast_from(&gone, P0, giant, vec![], Payment::from_pool()).is_err());
    // "Play": a land too.
    let s = resolve_top(&colorless_victor(&FOREST));
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Rule 611.2b: gone before the ability resolves, the duration never
/// begins; the card is exiled all the same.
#[test]
fn victor_mancha_gone_before_it_resolves() {
    let s = resolve_stack(&colorless_unsummon_victor(&colorless_victor(&HILL_GIANT)));
    let giant = exiled(&s, &HILL_GIANT);
    assert!(cast_from(&s, P0, giant, vec![], Payment::from_pool()).is_err());
}

// ----- Vision, Synthezoid Avenger ---------------------------------------------

/// `caster` casts Shock at the other player on `active`'s turn, with P0's
/// Vision on the battlefield.
fn colorless_vision(active: PlayerId, caster: PlayerId) -> GameState {
    let other = if caster == P0 { P1 } else { P0 };
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .active_player(active)
        .battlefield(P0, &[VISION_SYNTHEZOID_AVENGER])
        .hand(caster, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = if active == caster {
        s
    } else {
        act(&s, GameAction::pass(active))
    };
    cast(
        &s,
        caster,
        &SHOCK,
        vec![Target::Player(other)],
        Payment::from_pool(),
    )
}

#[test]
fn vision_reacts_to_spells_off_turn() {
    for (active, caster) in [(P0, P1), (P1, P0)] {
        let s = colorless_vision(active, caster);
        let vision = bf(&s, P0, &VISION_SYNTHEZOID_AVENGER);
        assert_eq!(colorless_modes(&s), [0, 1]);
        let grown = resolve_top(&colorless_mode(&s, 0));
        assert_eq!(pt(&grown, vision), (4, 4));
        let out = resolve_top(&colorless_mode(&s, 1));
        assert!(
            out.find_on_battlefield(P0, &VISION_SYNTHEZOID_AVENGER)
                .is_none()
        );
        // Rule 702.26a: it phases in during its controller's next untap step.
        let back = advance_until(&out, |s| {
            s.turn.number > out.turn.number
                && s.turn.active_player == P0
                && s.turn.step == Step::Upkeep
        });
        assert_eq!(bf(&back, P0, &VISION_SYNTHEZOID_AVENGER), vision);
    }
    for player in [P0, P1] {
        let s = colorless_vision(player, player);
        assert!(s.pending.is_none(), "it's that player's turn");
        assert_eq!(s.stack.len(), 1);
    }
}

// ----- More rulings and corners -----------------------------------------------

/// An ad-hoc {0} instant with these targets and this effect.
fn colorless_instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(colorless_id(name), name, "{0}").spell(targets, effect)
}

/// Rule 615.12: unpreventable damage is dealt, and the counters are still put
/// on the creature, before it could die (704.3).
#[test]
fn panther_habit_puts_counters_for_unpreventable_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[BEAR_CUB, LEYLINE_OF_PUNISHMENT])
        .attached(P0, &PANTHER_HABIT, P0, &BEAR_CUB)
        .hand(P0, &[LIGHTNING_BOLT])
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(cub)]);
    assert_eq!(pt(&s, cub), (5, 5));
    assert_eq!(s.object(cub).unwrap().damage, 3);
}

/// As if every object were a commander: a counter for each one you own that
/// deals combat damage to a player.
#[test]
fn jocasta_grows_as_your_commander_connects() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&JOCASTA_AUTOMATON_AVENGER))
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let jocasta = bf(&s, P0, &JOCASTA_AUTOMATON_AVENGER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_stack(&hit_unblocked(&s, cub));
    assert_eq!(pt(&s, jocasta), (3, 3));
    // Not the opponent's commander.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(pt(&s, jocasta), (3, 3));
}

/// As if every object were a commander: from the graveyard, she may return
/// tapped and attacking.
#[test]
fn jocasta_returns_attacking_with_your_commander() {
    let start = || {
        Scenario::new()
            .card_in_graveyard(P0, with_commanders(&JOCASTA_AUTOMATON_AVENGER))
            .battlefield(P0, &[BEAR_CUB])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .card_in_hand(
                P0,
                colorless_instant(
                    "Test Bury",
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                    Effect::exile(Objects::Target(0)),
                ),
            )
    };
    let s = start().step(Step::DeclareAttackers).build();
    let s = attack(&s, P0, &[bf(&s, P0, &BEAR_CUB)], P1);
    assert_eq!(s.stack.len(), 1);
    let asked = resolve_top(&s);
    let no = option(&asked, P0, 0);
    assert!(
        no.find_in_graveyard(P0, &JOCASTA_AUTOMATON_AVENGER)
            .is_some()
    );
    let yes = option(&asked, P0, 1);
    let jocasta = bf(&yes, P0, &JOCASTA_AUTOMATON_AVENGER);
    assert!(yes.object(jocasta).unwrap().tapped);
    assert!(yes.stack.is_empty(), "she never attacked (508.4)");
    let yes = advance_until(&yes, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(yes.player(P1).life, 16);
    // Gone from the graveyard in response: nothing.
    let card = s.find_in_graveyard(P0, &JOCASTA_AUTOMATON_AVENGER).unwrap();
    let bury = s.find_in_hand(P0, &colorless_id("Test Bury")).unwrap();
    let at = vec![Target::Object(card)];
    let gone = resolve_top(&cast_from(&s, P0, bury, at, Payment::from_pool()).unwrap());
    let gone = resolve_stack(&gone);
    assert!(gone.pending.is_none());
    assert!(
        gone.find_on_battlefield(P0, &JOCASTA_AUTOMATON_AVENGER)
            .is_none()
    );
    // The opponent attacks with theirs: nothing.
    let s = start()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .build();
    let s = attack(&s, P1, &[bf(&s, P1, &GRIZZLY_BEARS)], P0);
    assert!(s.stack.is_empty());
}

/// As if every object were a commander: equipping one you control costs {2}.
#[test]
fn unstable_molecule_suit_equips_a_commander_for_two() {
    let s = Scenario::new()
        .permanent(P0, with_commanders(&UNSTABLE_MOLECULE_SUIT))
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let suit = bf(&s, P0, &UNSTABLE_MOLECULE_SUIT);
    let quality = colorless_equip_quality(&s, suit);
    let at = |id| {
        let to = vec![Target::Object(id)];
        activate(&s, P0, suit, quality, to, Payment::from_pool())
    };
    assert!(at(bf(&s, P1, &BEAR_CUB)).is_err());
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&at(cub).unwrap());
    assert_eq!(pt(&s, cub), (4, 4));
}

/// "Equip Hero" targets a Hero you control.
#[test]
fn hulkbuster_armor_equips_only_your_hero() {
    let s = Scenario::new()
        .battlefield(P0, &[HULKBUSTER_ARMOR])
        .permanent(P1, colorless_hero())
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let armor = bf(&s, P0, &HULKBUSTER_ARMOR);
    let hero = bf(&s, P1, &colorless_hero_id());
    for i in [
        colorless_equip_quality(&s, armor),
        colorless_equip(&s, armor),
    ] {
        let to = vec![Target::Object(hero)];
        assert!(activate(&s, P0, armor, i, to, Payment::from_pool()).is_err());
    }
}

/// Rule 611.2c: a Vehicle arriving after the ability resolved isn't animated.
#[test]
fn thanos_copter_leaves_later_vehicles_alone() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[THE_THANOS_COPTER, THE_FANTASTICAR])
        .build();
    let s = resolve_top(&play(&s, P0, &THE_THANOS_COPTER, vec![]));
    let s = play(&s, P0, &THE_FANTASTICAR, vec![]);
    let car = bf(&s, P0, &THE_FANTASTICAR);
    assert!(!s.characteristics(car).unwrap().is_creature());
}

/// Destroyed in response, it can't be sacrificed: no Constructs.
#[test]
fn fantasticar_destroyed_in_response_makes_nothing() {
    let doom = colorless_instant(
        "Test Doom",
        vec![TargetSpec::permanent()],
        Effect::Destroy(Objects::Target(0)),
    );
    let mut s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THE_FANTASTICAR])
        .hand(P0, &[SHOCK, SHOCK, SHOCK, SHOCK])
        .card_in_hand(P0, doom)
        .build();
    for _ in 0..3 {
        s = colorless_fantasticar_shock(&s, false, false);
    }
    let at = vec![Target::Player(P1)];
    let s = cast(&s, P0, &SHOCK, at, Payment::from_pool());
    assert_eq!(s.stack.len(), 3, "the spell and both abilities");
    let car = vec![Target::Object(bf(&s, P0, &THE_FANTASTICAR))];
    let doom = s.find_in_hand(P0, &colorless_id("Test Doom")).unwrap();
    let mut s = cast_from(&s, P0, doom, car, Payment::from_pool()).unwrap();
    while !s.stack.is_empty() || s.pending.is_some() {
        s = match &s.pending {
            None => resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Sacrifice { .. },
                ..
            }) => panic!("nothing to sacrifice"),
            Some(_) => option(&s, P0, 0),
        };
    }
    assert!(s.find_in_graveyard(P0, &THE_FANTASTICAR).is_some());
    assert!(colorless_named(&s, P0, "Construct").is_empty());
}

/// Rule 508.1d: he attacks the opponent, not a planeswalker they control.
#[test]
fn galactus_attacks_the_player_not_a_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[GALACTUS_DEVOURER_OF_WORLDS])
        .permanent(P1, test_jace())
        .build();
    let s = to_declare_attackers(&s);
    let galactus = bf(&s, P0, &GALACTUS_DEVOURER_OF_WORLDS);
    let jace = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    let at = |target| {
        let attackers = vec![AttackDeclaration {
            attacker: galactus,
            target,
        }];
        apply(
            &s,
            GameAction::declare_attackers(P0, attackers).build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(at(AttackTarget::Planeswalker(jace)).is_err());
    assert!(at(AttackTarget::Player(P1)).is_ok());
}

// ----- Heart-Shaped Herb -------------------------------------------------------

fn colorless_herb(creature: Option<&OracleId>) -> GameState {
    let mut sc = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HEART_SHAPED_HERB])
        .hand(P0, &[LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1);
    if let Some(card) = creature {
        sc = sc.battlefield(P0, std::slice::from_ref(card));
    }
    sc.build()
}

#[test]
fn heart_shaped_herb_prevents_1_from_opponents_sources() {
    let s = colorless_herb(None);
    let bolt = |s: &GameState, by: PlayerId| {
        resolve_top(&cast(
            s,
            by,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ))
    };
    let yours = bolt(&s, P0);
    assert_eq!(yours.player(P0).life, 17);
    let theirs = bolt(&act(&s, GameAction::pass(P0)), P1);
    assert_eq!(theirs.player(P0).life, 18);
}

#[test]
fn heart_shaped_herb_returns_a_sacrificed_creature_stronger() {
    let s = colorless_herb(Some(&GRIZZLY_BEARS));
    let old = bf(&s, P0, &GRIZZLY_BEARS);
    let herb = bf(&s, P0, &HEART_SHAPED_HERB);
    let s = resolve_top(&activate(&s, P0, herb, 1, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &HEART_SHAPED_HERB).is_some());

    // Declined: nothing else happens.
    let no = option(&s, P0, 0);
    assert!(no.object(old).is_some() && no.monarch.is_none());

    let yes = option(&s, P0, 1);
    let yes = if yes.pending.is_some() {
        choose(&yes, P0, vec![old])
    } else {
        yes
    };
    let bears = bf(&yes, P0, &GRIZZLY_BEARS);
    assert_ne!(bears, old);
    assert_eq!(pt(&yes, bears), (5, 5));
    assert_eq!(yes.monarch, Some(P0));
    // The Herb, sacrificed as a cost, isn't "that card".
    assert!(yes.find_in_graveyard(P0, &HEART_SHAPED_HERB).is_some());
}

#[test]
fn heart_shaped_herb_with_no_creature_crowns_nobody() {
    let s = colorless_herb(None);
    let herb = bf(&s, P0, &HEART_SHAPED_HERB);
    let s = resolve_top(&activate(&s, P0, herb, 1, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(s.monarch, None);
    assert!(s.find_in_graveyard(P0, &HEART_SHAPED_HERB).is_some());
}

#[test]
fn heart_shaped_herb_a_sacrificed_token_doesnt_return_but_crowns_you() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HEART_SHAPED_HERB])
        .permanent(
            P0,
            CardDefinition::creature_token("Cat", &[Color::White], &["Cat"], 1, 1),
        )
        .build();
    let herb = bf(&s, P0, &HEART_SHAPED_HERB);
    let s = resolve_top(&activate(&s, P0, herb, 1, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    assert_eq!(s.permanents_controlled_by(P0).len(), 0);
    assert_eq!(s.monarch, Some(P0));
}

/// Molecule Man gives a card with miracle of its own another miracle
/// ability: its owner reveals it for either.
#[test]
fn molecule_man_and_a_card_with_miracle_of_its_own() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[MOLECULE_MAN])
        .library(P0, &[TERMINUS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some() || s.turn.step == Step::Draw);
    // With no mana, only Molecule Man's {0} can be paid: decline the other.
    let mut s = s;
    let mut asked = 0;
    while matches!(s.pending, Some(Decision::Miracle { .. })) {
        asked += 1;
        s = option(&s, P0, 1);
    }
    assert_eq!(asked, 2);
    assert_eq!(s.stack.len(), 2);
}
