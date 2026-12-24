//! Behaviour tests for the multicoloured cards of the core sets (Alpha to
//! Core Set 2021): each test casts, activates, triggers or attacks with the
//! card and checks the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn power(s: &GameState, id: ObjectId) -> i32 {
    s.power(id).unwrap()
}

fn toughness(s: &GameState, id: ObjectId) -> i32 {
    s.toughness(id).unwrap()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// Activates the loyalty ability of P0's `walker` whose text contains `cost`.
fn loyalty(s: &GameState, walker: &OracleId, cost: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

/// From P0's main phase to the declaration of attackers.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

// ----- Aerial Engineer --------------------------------------------------------------

/// "As long as you control an artifact, this creature gets +2/+0 and has
/// flying."
#[test]
fn aerial_engineer_grows_wings_with_an_artifact() {
    let s = Scenario::new().battlefield(P0, &[AERIAL_ENGINEER]).build();
    let engineer = s.find_on_battlefield(P0, &AERIAL_ENGINEER).unwrap();
    assert_eq!(power(&s, engineer), 2);
    assert!(!s.has_keyword(engineer, Keyword::Flying));

    let s = Scenario::new()
        .battlefield(P0, &[AERIAL_ENGINEER, ALADDINS_RING])
        .build();
    let engineer = s.find_on_battlefield(P0, &AERIAL_ENGINEER).unwrap();
    assert_eq!(power(&s, engineer), 4);
    assert_eq!(toughness(&s, engineer), 4);
    assert!(s.has_keyword(engineer, Keyword::Flying));
}

// ----- Alpine Houndmaster -----------------------------------------------------------

/// "When this creature enters, you may search your library for a card named
/// Alpine Watchdog and/or a card named Igneous Cur, reveal them, put them
/// into your hand, then shuffle."
#[test]
fn alpine_houndmaster_fetches_alpine_watchdog() {
    let s = Scenario::new()
        .hand(P0, &[ALPINE_HOUNDMASTER])
        .library(P0, &[FOREST, ALPINE_WATCHDOG, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALPINE_HOUNDMASTER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // "You may": yes.
    let s = option(&s, P0, 1);
    let watchdog = find_in_library(&s, P0, &ALPINE_WATCHDOG).unwrap();
    let s = choose(&s, P0, vec![watchdog]);
    assert!(s.find_in_hand(P0, &ALPINE_WATCHDOG).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

/// "Whenever this creature attacks, it gets +X/+0 until end of turn, where
/// X is the number of other attacking creatures."
#[test]
fn alpine_houndmaster_gets_bigger_with_other_attackers() {
    let s = Scenario::new()
        .battlefield(P0, &[ALPINE_HOUNDMASTER, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let hound = s.find_on_battlefield(P0, &ALPINE_HOUNDMASTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[hound, bear, lions], P1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, hound), 4);
    assert_eq!(toughness(&s, hound), 2);
}

// ----- Arcades, the Strategist ------------------------------------------------------

/// "Whenever a creature you control with defender enters, draw a card."
#[test]
fn arcades_draws_when_a_defender_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCADES_THE_STRATEGIST])
        .hand(P0, &[WALL_OF_JUNK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WALL_OF_JUNK, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// "Each creature you control with defender assigns combat damage equal to
/// its toughness rather than its power and can attack as though it didn't
/// have defender."
#[test]
fn arcades_lets_walls_attack_by_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCADES_THE_STRATEGIST, WALL_OF_JUNK])
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_JUNK).unwrap();
    let s = attack(&to_attackers(&s), P0, &[wall], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 13);
}

#[test]
fn a_wall_cant_attack_without_arcades() {
    let s = Scenario::new().battlefield(P0, &[WALL_OF_JUNK]).build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_JUNK).unwrap();
    let s = to_attackers(&s);
    let declare = vec![AttackDeclaration {
        attacker: wall,
        target: AttackTarget::Player(P1),
    }];
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, declare).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Blazing Hellhound ------------------------------------------------------------

/// "{1}, Sacrifice another creature: This creature deals 1 damage to any
/// target."
#[test]
fn blazing_hellhound_sacrifices_for_a_ping() {
    let s = Scenario::new()
        .battlefield(P0, &[BLAZING_HELLHOUND, BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let hound = s.find_on_battlefield(P0, &BLAZING_HELLHOUND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, hound, "Sacrifice another creature");
    // It can't sacrifice itself.
    let itself = Payment {
        additional: vec![AdditionalCost::Sacrifice(hound)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, hound, index, vec![Target::Player(P1)], itself).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, hound, index, vec![Target::Player(P1)], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 19);
}

// ----- Blood-Cursed Knight ----------------------------------------------------------

/// "As long as you control an enchantment, this creature gets +1/+1 and has
/// lifelink."
#[test]
fn blood_cursed_knight_needs_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_CURSED_KNIGHT])
        .build();
    let knight = s.find_on_battlefield(P0, &BLOOD_CURSED_KNIGHT).unwrap();
    assert_eq!((power(&s, knight), toughness(&s, knight)), (3, 2));
    assert!(!s.has_keyword(knight, Keyword::Lifelink));

    let s = Scenario::new()
        .battlefield(P0, &[BLOOD_CURSED_KNIGHT, MOLDERVINE_RECLAMATION])
        .build();
    let knight = s.find_on_battlefield(P0, &BLOOD_CURSED_KNIGHT).unwrap();
    assert_eq!((power(&s, knight), toughness(&s, knight)), (4, 3));
    assert!(s.has_keyword(knight, Keyword::Lifelink));
}

// ----- Bounding Krasis --------------------------------------------------------------

/// "Flash. When this creature enters, you may tap or untap target
/// creature."
#[test]
fn bounding_krasis_taps_a_creature_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[BOUNDING_KRASIS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNDING_KRASIS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // Tap (the first choice).
    let s = option(&s, P0, 0);
    assert!(s.object(lions).unwrap().tapped);
}

// ----- Brawl-Bash Ogre --------------------------------------------------------------

/// "Whenever this creature attacks, you may sacrifice another creature. If
/// you do, this creature gets +2/+2 until end of turn."
#[test]
fn brawl_bash_ogre_sacrifices_to_pump() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAWL_BASH_OGRE, BEAR_CUB])
        .build();
    let ogre = s.find_on_battlefield(P0, &BRAWL_BASH_OGRE).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(ogre, Keyword::Menace));
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[ogre], P1));
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!((power(&s, ogre), toughness(&s, ogre)), (5, 5));
}

#[test]
fn brawl_bash_ogre_may_decline() {
    let s = Scenario::new()
        .battlefield(P0, &[BRAWL_BASH_OGRE, BEAR_CUB])
        .build();
    let ogre = s.find_on_battlefield(P0, &BRAWL_BASH_OGRE).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[ogre], P1));
    let s = choose(&s, P0, vec![]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(power(&s, ogre), 3);
}

// ----- Chromium, the Mutable --------------------------------------------------------

/// "Discard a card: Until end of turn, Chromium becomes a Human with base
/// power and toughness 1/1, loses all abilities, and gains hexproof. It
/// can't be blocked this turn."
#[test]
fn chromium_hides_as_a_human() {
    let s = Scenario::new()
        .battlefield(P0, &[CHROMIUM_THE_MUTABLE])
        .hand(P0, &[FOREST])
        .build();
    let chromium = s.find_on_battlefield(P0, &CHROMIUM_THE_MUTABLE).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(s.has_keyword(chromium, Keyword::Flying));
    let index = ability_index(&s, chromium, "Discard a card");
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(forest)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, chromium, index, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!((power(&s, chromium), toughness(&s, chromium)), (1, 1));
    assert!(!s.has_keyword(chromium, Keyword::Flying));
    assert!(s.has_keyword(chromium, Keyword::Hexproof));
    let c = s.characteristics(chromium).unwrap();
    assert!(c.has_subtype("Human"));
    assert!(!c.has_subtype("Dragon"));
}

/// "Flash. This spell can't be countered."
#[test]
fn chromium_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[CHROMIUM_THE_MUTABLE])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .mana(P1, ManaType::Blue, 3)
        .step(Step::Upkeep)
        .build();
    let s = cast(&s, P0, &CHROMIUM_THE_MUTABLE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &CHROMIUM_THE_MUTABLE).is_some());
}

// ----- Citadel Castellan ------------------------------------------------------------

/// "Vigilance. Renown 2."
#[test]
fn citadel_castellan_becomes_renowned() {
    let s = Scenario::new()
        .battlefield(P0, &[CITADEL_CASTELLAN])
        .build();
    let castellan = s.find_on_battlefield(P0, &CITADEL_CASTELLAN).unwrap();
    let s = resolve_top(&hit_unblocked(&s, castellan));
    assert!(!s.object(castellan).unwrap().tapped, "vigilance");
    assert!(is_renowned(&s, castellan));
    assert_eq!(s.power(castellan), Some(4));
    assert_eq!(s.toughness(castellan), Some(5));
}

// ----- Conclave Mentor --------------------------------------------------------------

/// "If one or more +1/+1 counters would be put on a creature you control,
/// that many plus one +1/+1 counters are put on that creature instead."
#[test]
fn conclave_mentor_adds_a_counter() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[CONCLAVE_MENTOR, LORESCALE_COATL])
        .library(P0, &[FOREST])
        .build();
    let coatl = s.find_on_battlefield(P0, &LORESCALE_COATL).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, coatl), 2);
}

/// "When this creature dies, you gain life equal to its power."
#[test]
fn conclave_mentor_gains_its_power_on_death() {
    let s = Scenario::new()
        .battlefield(P0, &[CONCLAVE_MENTOR])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mentor = s.find_on_battlefield(P0, &CONCLAVE_MENTOR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(mentor)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &CONCLAVE_MENTOR).is_some());
    assert_eq!(s.player(P0).life, 22);
}

// ----- Corpse Knight ----------------------------------------------------------------

/// "Whenever another creature you control enters, each opponent loses 1
/// life."
#[test]
fn corpse_knight_drains_on_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CORPSE_KNIGHT])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Creeping Trailblazer ---------------------------------------------------------

/// "Other Elementals you control get +1/+0. {2}{R}{G}: This creature gets
/// +1/+1 until end of turn for each Elemental you control."
#[test]
fn creeping_trailblazer_pumps_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_TRAILBLAZER, LIGHTNING_STORMKIN, BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let trail = s.find_on_battlefield(P0, &CREEPING_TRAILBLAZER).unwrap();
    let kin = s.find_on_battlefield(P0, &LIGHTNING_STORMKIN).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(power(&s, kin), 3);
    assert_eq!(power(&s, bear), 2);
    assert_eq!(power(&s, trail), 2);
    let index = ability_index(&s, trail, "for each Elemental");
    let s = resolve_top(&activate(&s, P0, trail, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, trail), toughness(&s, trail)), (4, 4));
}

// ----- Dire Fleet Warmonger ---------------------------------------------------------

/// "At the beginning of combat on your turn, you may sacrifice another
/// creature. If you do, this creature gets +2/+2 and gains trample until
/// end of turn."
#[test]
fn dire_fleet_warmonger_sacrifices_at_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[DIRE_FLEET_WARMONGER, BEAR_CUB])
        .build();
    let orc = s.find_on_battlefield(P0, &DIRE_FLEET_WARMONGER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bear]);
    assert_eq!((power(&s, orc), toughness(&s, orc)), (5, 5));
    assert!(s.has_keyword(orc, Keyword::Trample));
}

// ----- Draconic Disciple ------------------------------------------------------------

/// "{T}: Add one mana of any color."
#[test]
fn draconic_disciple_taps_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACONIC_DISCIPLE])
        .build();
    let disciple = s.find_on_battlefield(P0, &DRACONIC_DISCIPLE).unwrap();
    let s = activate_for_mana(&s, P0, disciple, 0, Payment::default(), ManaType::Black).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
}

/// "{7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature
/// token with flying."
#[test]
fn draconic_disciple_becomes_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[DRACONIC_DISCIPLE])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let disciple = s.find_on_battlefield(P0, &DRACONIC_DISCIPLE).unwrap();
    let index = ability_index(&s, disciple, "Create a 5/5");
    let s = resolve_top(&activate(&s, P0, disciple, index, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &DRACONIC_DISCIPLE).is_some());
    let dragon = s
        .permanents()
        .find(|o| o.card.name == "Dragon Token")
        .unwrap()
        .id;
    assert_eq!((power(&s, dragon), toughness(&s, dragon)), (5, 5));
    assert!(s.has_keyword(dragon, Keyword::Flying));
}

// ----- Experimental Overload --------------------------------------------------------

/// "Create an X/X blue and red Weird creature token, where X is the number
/// of instant and sorcery cards in your graveyard. Then you may return an
/// instant or sorcery card from your graveyard to your hand. Exile
/// Experimental Overload."
#[test]
fn experimental_overload_makes_a_weird_and_regrows() {
    let s = Scenario::new()
        .hand(P0, &[EXPERIMENTAL_OVERLOAD])
        .graveyard(P0, &[SHOCK, LIGHTNING_BOLT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPERIMENTAL_OVERLOAD,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bolt]);
    let weird = s
        .permanents()
        .find(|o| o.card.name == "Weird Token")
        .unwrap()
        .id;
    assert_eq!((power(&s, weird), toughness(&s, weird)), (2, 2));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &EXPERIMENTAL_OVERLOAD).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Experimental Overload")
    );
}

// ----- Garruk, Apex Predator --------------------------------------------------------

/// "+1: Destroy another target planeswalker."
#[test]
fn garruk_apex_predator_destroys_another_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_APEX_PREDATOR])
        .battlefield(P1, &[AJANI_RESOLUTE])
        .build();
    let garruk = s.find_on_battlefield(P0, &GARRUK_APEX_PREDATOR).unwrap();
    let ajani = s.find_on_battlefield(P1, &AJANI_RESOLUTE).unwrap();
    let i = ability_index(&s, garruk, "+1: Destroy");
    // Not itself.
    assert!(
        activate(
            &s,
            P0,
            garruk,
            i,
            vec![Target::Object(garruk)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(&loyalty(
        &s,
        &GARRUK_APEX_PREDATOR,
        "+1: Destroy",
        vec![Target::Object(ajani)],
    ));
    assert!(s.find_in_graveyard(P1, &AJANI_RESOLUTE).is_some());
    assert_eq!(s.object(garruk).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// "+1: Create a 3/3 black Beast creature token with deathtouch."
#[test]
fn garruk_apex_predator_makes_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_APEX_PREDATOR])
        .build();
    let s = resolve_top(&loyalty(&s, &GARRUK_APEX_PREDATOR, "+1: Create", vec![]));
    let beasts = tokens_named(&s, P0, "Beast Token");
    assert_eq!(beasts.len(), 1);
    assert_eq!((power(&s, beasts[0]), toughness(&s, beasts[0])), (3, 3));
    assert!(s.has_keyword(beasts[0], Keyword::Deathtouch));
}

/// "−3: Destroy target creature. You gain life equal to its toughness."
#[test]
fn garruk_apex_predator_eats_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_APEX_PREDATOR])
        .battlefield(P1, &[WALL_OF_JUNK])
        .build();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &GARRUK_APEX_PREDATOR,
        "−3:",
        vec![Target::Object(wall)],
    ));
    assert!(s.find_in_graveyard(P1, &WALL_OF_JUNK).is_some());
    assert_eq!(s.player(P0).life, 27);
}

/// "−8: Target opponent gets an emblem with "Whenever a creature attacks
/// you, it gets +5/+5 and gains trample until end of turn.""
#[test]
fn garruk_apex_predator_emblem_empowers_creatures_attacking_the_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_APEX_PREDATOR, BEAR_CUB])
        .counters(P0, &GARRUK_APEX_PREDATOR, CounterKind::Loyalty, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &GARRUK_APEX_PREDATOR,
        "−8:",
        vec![Target::Player(P1)],
    ));
    let s = attack(&to_attackers(&s), P0, &[bear], P1);
    assert!(!s.stack.is_empty(), "the emblem triggers");
    let s = resolve_top(&s);
    assert_eq!((power(&s, bear), toughness(&s, bear)), (7, 7));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

// ----- Indulging Patrician ----------------------------------------------------------

/// "At the beginning of your end step, if you gained 3 or more life this
/// turn, each opponent loses 3 life."
#[test]
fn indulging_patrician_drains_after_a_big_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[INDULGING_PATRICIAN])
        .hand(P0, &[ANGELS_MERCY])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &ANGELS_MERCY, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn indulging_patrician_does_nothing_without_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[INDULGING_PATRICIAN])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P1).life, 20);
}

// ----- Iroas's Champion -------------------------------------------------------------

#[test]
fn iroass_champion_has_double_strike() {
    let s = Scenario::new().battlefield(P0, &[IROASS_CHAMPION]).build();
    let champion = s.find_on_battlefield(P0, &IROASS_CHAMPION).unwrap();
    let s = resolve_top(&hit_unblocked(&s, champion));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.has_keyword(champion, Keyword::DoubleStrike));
    assert_eq!(s.player(P1).life, 16);
}

// ----- Ironroot Warlord -------------------------------------------------------------

/// "Ironroot Warlord's power is equal to the number of creatures you
/// control. {3}{G}{W}: Create a 1/1 white Soldier creature token."
#[test]
fn ironroot_warlord_counts_its_army() {
    let s = Scenario::new()
        .battlefield(P0, &[IRONROOT_WARLORD, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let warlord = s.find_on_battlefield(P0, &IRONROOT_WARLORD).unwrap();
    assert_eq!((power(&s, warlord), toughness(&s, warlord)), (2, 5));
    let index = ability_index(&s, warlord, "Create a 1/1 white Soldier");
    let s = resolve_top(&activate(&s, P0, warlord, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(power(&s, warlord), 3);
}

// ----- Kaalia, Zenith Seeker --------------------------------------------------------

/// "When Kaalia enters, look at the top six cards of your library. You may
/// reveal an Angel card, a Demon card, and/or a Dragon card from among
/// them and put them into your hand. Put the rest on the bottom of your
/// library in a random order."
#[test]
fn kaalia_takes_one_of_each_kind() {
    let s = Scenario::new()
        .hand(P0, &[KAALIA_ZENITH_SEEKER])
        .library(
            P0,
            &[
                SERRA_ANGEL,
                FOREST,
                SHIVAN_DRAGON,
                ABYSSAL_HARVESTER,
                SERRA_ANGEL,
                FOREST,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KAALIA_ZENITH_SEEKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let library = s.player(P0).library.clone();
    let (angel, dragon, demon, angel2) = (library[0], library[2], library[3], library[4]);
    // Two Angels can't both be taken.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel, angel2],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![angel, dragon, demon]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_in_hand(P0, &SHIVAN_DRAGON).is_some());
    assert!(s.find_in_hand(P0, &ABYSSAL_HARVESTER).is_some());
    // The seventh card is now on top; the other three went to the bottom.
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.object(s.player(P0).library[0]).unwrap();
    assert_eq!(top.card.name, "Bear Cub");
}

// ----- Kethis, the Hidden Hand ------------------------------------------------------

/// "Legendary spells you cast cost {1} less to cast."
#[test]
fn kethis_makes_legendary_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[KETHIS_THE_HIDDEN_HAND])
        .hand(P0, &[KYKAR_WINDS_FURY])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &KYKAR_WINDS_FURY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &KYKAR_WINDS_FURY).is_some());
}

/// "Exile two legendary cards from your graveyard: Until end of turn, each
/// legendary card in your graveyard gains "You may play this card from
/// your graveyard.""
#[test]
fn kethis_lets_legends_be_played_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[KETHIS_THE_HIDDEN_HAND])
        .graveyard(
            P0,
            &[
                KAALIA_ZENITH_SEEKER,
                CHROMIUM_THE_MUTABLE,
                NIAMBI_ESTEEMED_SPEAKER,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let kethis = s.find_on_battlefield(P0, &KETHIS_THE_HIDDEN_HAND).unwrap();
    let kaalia = s.find_in_graveyard(P0, &KAALIA_ZENITH_SEEKER).unwrap();
    let chromium = s.find_in_graveyard(P0, &CHROMIUM_THE_MUTABLE).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, kethis, "Exile two legendary cards");
    // A nonlegendary card can't pay.
    let wrong = Payment {
        additional: vec![AdditionalCost::Exile(kaalia), AdditionalCost::Exile(bear)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, kethis, index, vec![], wrong).is_err());
    let pay = Payment {
        additional: vec![
            AdditionalCost::Exile(kaalia),
            AdditionalCost::Exile(chromium),
        ],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, kethis, index, vec![], pay).unwrap());
    let niambi = s.find_in_graveyard(P0, &NIAMBI_ESTEEMED_SPEAKER).unwrap();
    // Niambi costs {W}{U}; Kethis takes nothing off coloured mana.
    let s = cast_from(&s, P0, niambi, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &NIAMBI_ESTEEMED_SPEAKER)
            .is_some()
    );
    // The Bear Cub isn't legendary.
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(cast_from(&s, P0, bear, vec![], Payment::default()).is_err());
}

// ----- Kykar, Wind's Fury -----------------------------------------------------------

/// "Whenever you cast a noncreature spell, create a 1/1 white Spirit
/// creature token with flying. Sacrifice a Spirit: Add {R}."
#[test]
fn kykar_makes_spirits_and_burns_them_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[KYKAR_WINDS_FURY])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let kykar = s.find_on_battlefield(P0, &KYKAR_WINDS_FURY).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
    let spirits = tokens_named(&s, P0, "Spirit Token");
    assert_eq!(spirits.len(), 1);
    assert!(s.has_keyword(spirits[0], Keyword::Flying));
    let mana = s
        .abilities_of(kykar)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(spirits[0])],
        ..Payment::default()
    };
    let s = activate(&s, P0, kykar, mana, vec![], pay).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(tokens_named(&s, P0, "Spirit Token").is_empty());
}

// ----- Leafkin Avenger --------------------------------------------------------------

/// "{T}: Add {G} for each creature with power 4 or greater you control."
#[test]
fn leafkin_avenger_counts_big_creatures_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAFKIN_AVENGER, BLAZING_HELLHOUND, BEAR_CUB])
        .build();
    let leafkin = s.find_on_battlefield(P0, &LEAFKIN_AVENGER).unwrap();
    let s = activate(&s, P0, leafkin, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

/// "{7}{R}: This creature deals damage equal to its power to target player
/// or planeswalker."
#[test]
fn leafkin_avenger_hurls_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAFKIN_AVENGER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let leafkin = s.find_on_battlefield(P0, &LEAFKIN_AVENGER).unwrap();
    let index = ability_index(&s, leafkin, "deals damage equal to its power");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            leafkin,
            index,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 16);
}

// ----- Lightning Stormkin -----------------------------------------------------------

#[test]
fn lightning_stormkin_attacks_the_turn_it_arrives() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_STORMKIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STORMKIN,
        vec![],
        Payment::from_pool(),
    ));
    let kin = s.find_on_battlefield(P0, &LIGHTNING_STORMKIN).unwrap();
    assert!(s.has_keyword(kin, Keyword::Flying));
    let s = attack(&to_attackers(&s), P0, &[kin], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Lorescale Coatl --------------------------------------------------------------

/// "Whenever you draw a card, put a +1/+1 counter on this creature."
#[test]
fn lorescale_coatl_grows_on_the_draw() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[LORESCALE_COATL])
        .library(P0, &[FOREST])
        .build();
    let coatl = s.find_on_battlefield(P0, &LORESCALE_COATL).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, coatl), 1);
}

// ----- Moldervine Reclamation -------------------------------------------------------

/// "Whenever a creature you control dies, you gain 1 life and draw a card."
#[test]
fn moldervine_reclamation_pays_off_a_death() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLDERVINE_RECLAMATION, BLAZING_HELLHOUND, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let hound = s.find_on_battlefield(P0, &BLAZING_HELLHOUND).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    let index = ability_index(&s, hound, "Sacrifice another creature");
    let s = activate(&s, P0, hound, index, vec![Target::Player(P1)], pay).unwrap();
    // The death trigger is above the ping.
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Niambi, Esteemed Speaker -----------------------------------------------------

/// "When Niambi enters, you may return another target creature you control
/// to its owner's hand. If you do, you gain life equal to that creature's
/// mana value."
#[test]
fn niambi_returns_a_creature_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[NIAMBI_ESTEEMED_SPEAKER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NIAMBI_ESTEEMED_SPEAKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(declined.player(P0).life, 20);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 22);
}

/// "{1}{W}{U}, {T}, Discard a legendary card: Draw two cards."
#[test]
fn niambi_discards_a_legend_to_draw_two() {
    let s = Scenario::new()
        .battlefield(P0, &[NIAMBI_ESTEEMED_SPEAKER])
        .hand(P0, &[KAALIA_ZENITH_SEEKER, BEAR_CUB])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let niambi = s.find_on_battlefield(P0, &NIAMBI_ESTEEMED_SPEAKER).unwrap();
    let kaalia = s.find_in_hand(P0, &KAALIA_ZENITH_SEEKER).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, niambi, "Draw two cards");
    let wrong = Payment {
        additional: vec![AdditionalCost::Discard(bear)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, niambi, index, vec![], wrong).is_err());
    let pay = Payment {
        additional: vec![AdditionalCost::Discard(kaalia)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, niambi, index, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &KAALIA_ZENITH_SEEKER).is_some());
    assert_eq!(s.player(P0).hand.len(), 3);
}

// ----- Nicol Bolas, Planeswalker ----------------------------------------------------

/// "+3: Destroy target noncreature permanent."
#[test]
fn nicol_bolas_planeswalker_destroys_a_noncreature_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_PLANESWALKER])
        .battlefield(P1, &[MOLDERVINE_RECLAMATION, BEAR_CUB])
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_PLANESWALKER)
        .unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let enchantment = s.find_on_battlefield(P1, &MOLDERVINE_RECLAMATION).unwrap();
    let i = ability_index(&s, bolas, "+3:");
    assert!(
        activate(
            &s,
            P0,
            bolas,
            i,
            vec![Target::Object(bear)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_PLANESWALKER,
        "+3:",
        vec![Target::Object(enchantment)],
    ));
    assert!(s.find_in_graveyard(P1, &MOLDERVINE_RECLAMATION).is_some());
}

/// "−2: Gain control of target creature."
#[test]
fn nicol_bolas_planeswalker_steals_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_PLANESWALKER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_PLANESWALKER,
        "−2:",
        vec![Target::Object(bear)],
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.object(bear).unwrap().controller, P0);
}

/// "−9: Nicol Bolas deals 7 damage to target player or planeswalker. That
/// player or that planeswalker's controller discards seven cards, then
/// sacrifices seven permanents of their choice."
#[test]
fn nicol_bolas_planeswalker_ruins_a_player() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_PLANESWALKER])
        .counters(P0, &NICOL_BOLAS_PLANESWALKER, CounterKind::Loyalty, 4)
        .battlefield(P1, &[BEAR_CUB, FOREST, FOREST])
        .hand(P1, &[FOREST, SHOCK])
        .build();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_PLANESWALKER,
        "−9:",
        vec![Target::Player(P1)],
    ));
    assert_eq!(s.player(P1).life, 13);
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 0);
}

#[test]
fn nicol_bolas_planeswalker_ruins_a_planeswalkers_controller() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_PLANESWALKER])
        .counters(P0, &NICOL_BOLAS_PLANESWALKER, CounterKind::Loyalty, 4)
        .battlefield(P1, &[AJANI_RESOLUTE, BEAR_CUB])
        .hand(P1, &[FOREST])
        .build();
    let ajani = s.find_on_battlefield(P1, &AJANI_RESOLUTE).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_PLANESWALKER,
        "−9:",
        vec![Target::Object(ajani)],
    ));
    assert_eq!(s.player(P1).life, 20);
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P1, &AJANI_RESOLUTE).is_some());
}

/// Answers a trigger's target decision when the engine asks for one.
fn trigger_targets_if_asked(s: &GameState, targets: Vec<Target>) -> GameState {
    match &s.pending {
        Some(Decision::TriggerTargets { player, .. }) => choose_targets(s, *player, targets),
        _ => s.clone(),
    }
}

/// How many abilities from the named source are on the stack.
fn stacked_from(s: &GameState, name: &str) -> usize {
    s.stack
        .iter()
        .filter(|e| matches!(&e.source, mtg_engine::stack::StackSource::Ability { source_name, .. } if source_name == name))
        .count()
}

// ----- Nicol Bolas, the Ravager -----------------------------------------------------

/// "When Nicol Bolas enters, each opponent discards a card."
#[test]
fn nicol_bolas_the_ravager_makes_the_opponent_discard() {
    let s = Scenario::new()
        .hand(P0, &[NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.player(P1).hand.is_empty());
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
}

/// "{4}{U}{B}{R}: Exile Nicol Bolas, then return him to the battlefield
/// transformed under his owner's control. Activate only as a sorcery."
#[test]
fn nicol_bolas_the_ravager_rises_as_the_arisen() {
    let s = Scenario::new()
        .battlefield(P0, &[NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN)
        .unwrap();
    let i = ability_index(&s, bolas, "{4}{U}{B}{R}");
    let s = resolve_top(&activate(&s, P0, bolas, i, vec![], Payment::from_pool()).unwrap());
    let arisen = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN)
        .unwrap();
    assert_ne!(arisen, bolas);
    let o = s.object(arisen).unwrap();
    assert_eq!(o.card.name, "Nicol Bolas, the Arisen");
    assert_eq!(o.counter(&CounterKind::Loyalty), 7);
}

#[test]
fn nicol_bolas_the_ravager_transforms_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .battlefield(P0, &[NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bolas = s
        .find_on_battlefield(P0, &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN)
        .unwrap();
    let i = ability_index(&s, bolas, "{4}{U}{B}{R}");
    assert!(activate(&s, P0, bolas, i, vec![], Payment::from_pool()).is_err());
}

fn arisen(loyalty_added: u32) -> Scenario {
    Scenario::new()
        .battlefield_transformed(P0, &[NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN])
        .counters(
            P0,
            &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
            CounterKind::Loyalty,
            loyalty_added,
        )
}

/// "+2: Draw two cards."
#[test]
fn nicol_bolas_the_arisen_draws_two() {
    let s = arisen(0).library(P0, &[FOREST, SHOCK, FOREST]).build();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        "+2:",
        vec![],
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// "−3: Nicol Bolas deals 10 damage to target creature or planeswalker."
#[test]
fn nicol_bolas_the_arisen_blasts_a_creature() {
    let s = arisen(0).battlefield(P1, &[AIR_ELEMENTAL]).build();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        "−3:",
        vec![Target::Object(elemental)],
    ));
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

/// "−4: Put target creature or planeswalker card from a graveyard onto the
/// battlefield under your control."
#[test]
fn nicol_bolas_the_arisen_reanimates_from_any_graveyard() {
    let s = arisen(0).graveyard(P1, &[AIR_ELEMENTAL]).build();
    let card = s.find_in_graveyard(P1, &AIR_ELEMENTAL).unwrap();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        "−4:",
        vec![Target::Object(card)],
    ));
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
}

/// "−12: Exile all but the bottom card of target player's library."
#[test]
fn nicol_bolas_the_arisen_exiles_all_but_the_bottom_card() {
    let s = arisen(5).library(P1, &[SHOCK, FOREST, BEAR_CUB]).build();
    let s = resolve_top(&loyalty(
        &s,
        &NICOL_BOLAS_THE_RAVAGER_NICOL_BOLAS_THE_ARISEN,
        "−12:",
        vec![Target::Player(P1)],
    ));
    let library = &s.player(P1).library;
    assert_eq!(library.len(), 1);
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
    exiled(&s, &SHOCK);
    exiled(&s, &FOREST);
}

// ----- Obsessive Stitcher -----------------------------------------------------------

/// "{T}: Draw a card, then discard a card."
#[test]
fn obsessive_stitcher_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSESSIVE_STITCHER])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .build();
    let stitcher = s.find_on_battlefield(P0, &OBSESSIVE_STITCHER).unwrap();
    let i = ability_index(&s, stitcher, "Draw a card, then discard");
    let s = resolve_top(&activate(&s, P0, stitcher, i, vec![], Payment::default()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// "{2}{U}{B}, {T}, Sacrifice this creature: Return target creature card
/// from your graveyard to the battlefield."
#[test]
fn obsessive_stitcher_sacrifices_to_reanimate() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSESSIVE_STITCHER])
        .graveyard(P0, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let stitcher = s.find_on_battlefield(P0, &OBSESSIVE_STITCHER).unwrap();
    let card = s.find_in_graveyard(P0, &AIR_ELEMENTAL).unwrap();
    let i = ability_index(&s, stitcher, "Sacrifice this creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            stitcher,
            i,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    assert!(s.find_in_graveyard(P0, &OBSESSIVE_STITCHER).is_some());
}

// ----- Ogre Siegebreaker ------------------------------------------------------------

/// "{2}{B}{R}: Destroy target creature that was dealt damage this turn."
#[test]
fn ogre_siegebreaker_finishes_a_damaged_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OGRE_SIEGEBREAKER])
        .battlefield(P1, &[AIR_ELEMENTAL, BEAR_CUB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ogre = s.find_on_battlefield(P0, &OGRE_SIEGEBREAKER).unwrap();
    let elemental = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, ogre, "Destroy target creature");
    // Nothing was dealt damage yet.
    assert!(
        activate(
            &s,
            P0,
            ogre,
            i,
            vec![Target::Object(elemental)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elemental)],
        Payment::from_pool(),
    ));
    assert!(
        activate(
            &s,
            P0,
            ogre,
            i,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ogre,
            i,
            vec![Target::Object(elemental)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &AIR_ELEMENTAL).is_some());
}

// ----- Omnath, Locus of the Roil ----------------------------------------------------

/// "When Omnath enters, it deals damage to any target equal to the number
/// of Elementals you control."
#[test]
fn omnath_locus_of_the_roil_counts_elementals() {
    let s = Scenario::new()
        .battlefield(P0, &[LIGHTNING_STORMKIN])
        .hand(P0, &[OMNATH_LOCUS_OF_THE_ROIL])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OMNATH_LOCUS_OF_THE_ROIL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

/// "Landfall — Whenever a land you control enters, put a +1/+1 counter on
/// target Elemental you control. If you control eight or more lands, draw
/// a card."
#[test]
fn omnath_locus_of_the_roil_grows_an_elemental_and_draws_with_eight_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNATH_LOCUS_OF_THE_ROIL, LIGHTNING_STORMKIN])
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let stormkin = s.find_on_battlefield(P0, &LIGHTNING_STORMKIN).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = choose_targets(&s, P0, vec![Target::Object(stormkin)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, stormkin), 1);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

#[test]
fn omnath_locus_of_the_roil_doesnt_draw_with_fewer_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[OMNATH_LOCUS_OF_THE_ROIL])
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[FOREST])
        .library(P0, &[SHOCK])
        .build();
    let omnath = s
        .find_on_battlefield(P0, &OMNATH_LOCUS_OF_THE_ROIL)
        .unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = trigger_targets_if_asked(&s, vec![Target::Object(omnath)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, omnath), 1);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Palladia-Mors, the Ruiner ----------------------------------------------------

/// "Palladia-Mors has hexproof as long as it hasn't dealt damage yet."
#[test]
fn palladia_mors_loses_hexproof_once_it_deals_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[PALLADIA_MORS_THE_RUINER])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &PALLADIA_MORS_THE_RUINER)
        .unwrap();
    assert!(s.has_keyword(dragon, Keyword::Hexproof));
    assert!(s.has_keyword(dragon, Keyword::Trample));
    let s = hit_unblocked(&s, dragon);
    assert_eq!(s.player(P1).life, 14);
    assert!(!s.object(dragon).unwrap().tapped, "vigilance");
    assert!(!s.has_keyword(dragon, Keyword::Hexproof));
}

// ----- Poison-Tip Archer ------------------------------------------------------------

/// "Whenever another creature dies, each opponent loses 1 life."
#[test]
fn poison_tip_archer_drains_on_any_death() {
    let s = Scenario::new()
        .battlefield(P0, &[POISON_TIP_ARCHER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let archer = s.find_on_battlefield(P0, &POISON_TIP_ARCHER).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(archer, Keyword::Reach));
    assert!(s.has_keyword(archer, Keyword::Deathtouch));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Possessed Skaab --------------------------------------------------------------

/// "When this creature enters, return target instant, sorcery, or creature
/// card from your graveyard to your hand."
#[test]
fn possessed_skaab_regrows_an_instant() {
    let s = Scenario::new()
        .hand(P0, &[POSSESSED_SKAAB])
        .graveyard(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &POSSESSED_SKAAB,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card isn't a legal target"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(shock)]);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

/// "If this creature would die, exile it instead."
#[test]
fn possessed_skaab_is_exiled_instead_of_dying() {
    let s = Scenario::new()
        .battlefield(P0, &[POSSESSED_SKAAB])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skaab = s.find_on_battlefield(P0, &POSSESSED_SKAAB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(skaab)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &POSSESSED_SKAAB).is_none());
    exiled(&s, &POSSESSED_SKAAB);
}

// ----- Psychic Symbiont -------------------------------------------------------------

/// "When this creature enters, target opponent discards a card and you draw
/// a card."
#[test]
fn psychic_symbiont_trades_a_card() {
    let s = Scenario::new()
        .hand(P0, &[PSYCHIC_SYMBIONT])
        .hand(P1, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PSYCHIC_SYMBIONT,
        vec![],
        Payment::from_pool(),
    ));
    let s = trigger_targets_if_asked(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Radha, Heart of Keld ---------------------------------------------------------

/// "During your turn, Radha has first strike."
#[test]
fn radha_has_first_strike_only_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .build();
    let radha = s.find_on_battlefield(P0, &RADHA_HEART_OF_KELD).unwrap();
    assert!(s.has_keyword(radha, Keyword::FirstStrike));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .build();
    let radha = s.find_on_battlefield(P0, &RADHA_HEART_OF_KELD).unwrap();
    assert!(!s.has_keyword(radha, Keyword::FirstStrike));
}

/// "You may look at the top card of your library any time, and you may play
/// lands from the top of your library."
#[test]
fn radha_plays_a_land_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .library(P0, &[FOREST, MOUNTAIN])
        .build();
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Only the top card: the Mountain is now on top, but a land was played.
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn radha_doesnt_play_a_land_below_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD])
        .library(P0, &[SHOCK, FOREST])
        .build();
    let second = s.player(P0).library[1];
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, second).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

/// "{4}{R}{G}: Radha gets +X/+X until end of turn, where X is the number of
/// lands you control."
#[test]
fn radha_pumps_by_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[RADHA_HEART_OF_KELD, FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let radha = s.find_on_battlefield(P0, &RADHA_HEART_OF_KELD).unwrap();
    let i = ability_index(&s, radha, "{4}{R}{G}");
    let s = resolve_top(&activate(&s, P0, radha, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, radha), toughness(&s, radha)), (6, 6));
}

// ----- Reclusive Artificer ----------------------------------------------------------

/// "Haste. When this creature enters, you may have it deal damage to target
/// creature equal to the number of artifacts you control."
#[test]
fn reclusive_artificer_hits_for_each_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[ALADDINS_RING, ALADDINS_RING])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[RECLUSIVE_ARTIFICER])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECLUSIVE_ARTIFICER,
        vec![],
        Payment::from_pool(),
    ));
    let artificer = s.find_on_battlefield(P0, &RECLUSIVE_ARTIFICER).unwrap();
    assert!(s.has_keyword(artificer, Keyword::Haste));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Regal Bloodlord --------------------------------------------------------------

/// "At the beginning of each end step, if you gained life this turn, create
/// a 1/1 black Bat creature token with flying."
#[test]
fn regal_bloodlord_makes_a_bat_after_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[REGAL_BLOODLORD])
        .hand(P0, &[BLESSED_WINE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLESSED_WINE, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let bats = tokens_named(&s, P0, "Bat Token");
    assert_eq!(bats.len(), 1);
    assert!(s.has_keyword(bats[0], Keyword::Flying));
}

#[test]
fn regal_bloodlord_makes_nothing_without_life_gain() {
    let s = Scenario::new().battlefield(P0, &[REGAL_BLOODLORD]).build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Bat Token").is_empty());
}

// ----- Rienne, Angel of Rebirth -----------------------------------------------------

/// "Other multicolored creatures you control get +1/+0."
#[test]
fn rienne_pumps_other_multicolored_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[RIENNE_ANGEL_OF_REBIRTH, SATYR_ENCHANTER, BEAR_CUB])
        .build();
    let rienne = s.find_on_battlefield(P0, &RIENNE_ANGEL_OF_REBIRTH).unwrap();
    let satyr = s.find_on_battlefield(P0, &SATYR_ENCHANTER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, satyr), toughness(&s, satyr)), (3, 2));
    assert_eq!(power(&s, bear), 2);
    assert_eq!(power(&s, rienne), 5);
}

/// "Whenever another multicolored creature you control dies, return it to
/// its owner's hand at the beginning of the next end step."
#[test]
fn rienne_returns_a_dead_multicolored_creature_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[RIENNE_ANGEL_OF_REBIRTH, SATYR_ENCHANTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let satyr = s.find_on_battlefield(P0, &SATYR_ENCHANTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(satyr)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &SATYR_ENCHANTER).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SATYR_ENCHANTER).is_some());
}

// ----- Rin and Seri, Inseparable ----------------------------------------------------

/// "Whenever you cast a Dog spell, create a 1/1 green Cat creature token.
/// Whenever you cast a Cat spell, create a 1/1 white Dog creature token."
#[test]
fn rin_and_seri_trade_dogs_for_cats() {
    let s = Scenario::new()
        .battlefield(P0, &[RIN_AND_SERI_INSEPARABLE])
        .hand(P0, &[ALPINE_WATCHDOG, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ALPINE_WATCHDOG,
        vec![],
        Payment::from_pool(),
    ));
    let cats = tokens_named(&s, P0, "Cat Token");
    assert_eq!(cats.len(), 1);
    assert!(
        s.characteristics(cats[0])
            .unwrap()
            .colors
            .contains(&mtg_engine::mana::Color::Green)
    );
    let s = resolve_top(&s);
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Dog Token").len(), 1);
}

/// "{R}{G}{W}, {T}: Rin and Seri deals damage to any target equal to the
/// number of Dogs you control. You gain life equal to the number of Cats
/// you control."
#[test]
fn rin_and_seri_count_dogs_and_cats() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RIN_AND_SERI_INSEPARABLE,
                ALPINE_WATCHDOG,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let rin = s
        .find_on_battlefield(P0, &RIN_AND_SERI_INSEPARABLE)
        .unwrap();
    let i = ability_index(&s, rin, "{R}{G}{W}, {T}");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            rin,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // Dogs: Rin and Seri and the Watchdog; Cats: Rin and Seri and two Lions.
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 23);
}

// ----- Risen Reef -------------------------------------------------------------------

/// Answers Risen Reef's look at the top card: puts `take` there if asked.
fn risen_reef_look(s: &GameState, take: Vec<ObjectId>) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice { .. }) => choose(s, P0, take),
        _ => s.clone(),
    }
}

/// "Whenever this creature or another Elemental you control enters, look
/// at the top card of your library. If it's a land card, you may put it
/// onto the battlefield tapped. ..."
#[test]
fn risen_reef_puts_a_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[RISEN_REEF])
        .hand(P0, &[LIGHTNING_STORMKIN])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_STORMKIN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forest = s.player(P0).library[0];
    let s = risen_reef_look(&s, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// "... If you don't put the card onto the battlefield, put it into your
/// hand."
#[test]
fn risen_reef_otherwise_puts_the_card_into_your_hand() {
    let s = Scenario::new()
        .hand(P0, &[RISEN_REEF])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RISEN_REEF, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let shock = s.player(P0).library[0];
    // Not a land: no choice to put it onto the battlefield, so it's the hand.
    let s = risen_reef_look(&s, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(s.pending.is_none());
}

#[test]
fn risen_reef_may_keep_a_land_for_the_hand() {
    let s = Scenario::new()
        .hand(P0, &[RISEN_REEF])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &RISEN_REEF, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let forest = s.player(P0).library[0];
    let s = risen_reef_look(&s, vec![]);
    let s = risen_reef_look(&s, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

// ----- Sanctum of All ---------------------------------------------------------------

/// "At the beginning of your upkeep, you may search your library and/or
/// graveyard for a Shrine card and put it onto the battlefield. If you
/// search your library this way, shuffle."
#[test]
fn sanctum_of_all_fetches_a_shrine_at_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[SANCTUM_OF_ALL])
        .graveyard(P0, &[NORTHERN_AIR_TEMPLE])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    // "You may": yes; then which zones: the graveyard alone (the second).
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    let temple = s.find_in_graveyard(P0, &NORTHERN_AIR_TEMPLE).unwrap();
    let s = choose(&s, P0, vec![temple]);
    assert!(s.find_on_battlefield(P0, &NORTHERN_AIR_TEMPLE).is_some());
}

/// "If a triggered ability of another Shrine you control triggers while you
/// control six or more Shrines, that ability triggers an additional time."
#[test]
fn sanctum_of_all_doubles_shrine_triggers_with_six_shrines() {
    let with = |shrines: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, shrines)
            .hand(P0, &[CRESCENT_ISLAND_TEMPLE])
            .unknown_library(P0, 10)
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &CRESCENT_ISLAND_TEMPLE,
            vec![],
            Payment::from_pool(),
        ));
        stacked_from(&s, "Northern Air Temple")
    };
    // Five Shrines once the Temple is in: once.
    assert_eq!(
        with(&[
            SANCTUM_OF_ALL,
            NORTHERN_AIR_TEMPLE,
            SOUTHERN_AIR_TEMPLE,
            THE_SPIRIT_OASIS
        ]),
        1
    );
    // Six: twice.
    assert_eq!(
        with(&[
            SANCTUM_OF_ALL,
            NORTHERN_AIR_TEMPLE,
            SOUTHERN_AIR_TEMPLE,
            THE_SPIRIT_OASIS,
            KYOSHI_ISLAND_PLAZA
        ]),
        2
    );
}

// ----- Satyr Enchanter --------------------------------------------------------------

/// "Whenever you cast an enchantment spell, draw a card."
#[test]
fn satyr_enchanter_draws_on_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[SATYR_ENCHANTER])
        .hand(P0, &[AJANIS_WELCOME])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &AJANIS_WELCOME, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Shaman of the Pack -----------------------------------------------------------

/// "When this creature enters, target opponent loses life equal to the
/// number of Elves you control."
#[test]
fn shaman_of_the_pack_drains_per_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_ELVES])
        .hand(P0, &[SHAMAN_OF_THE_PACK])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHAMAN_OF_THE_PACK,
        vec![],
        Payment::from_pool(),
    ));
    let s = trigger_targets_if_asked(&s, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Skyknight Vanguard -----------------------------------------------------------

/// "Whenever this creature attacks, create a 1/1 white Soldier creature
/// token that's tapped and attacking."
#[test]
fn skyknight_vanguard_brings_an_attacking_soldier() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYKNIGHT_VANGUARD])
        .build();
    let knight = s.find_on_battlefield(P0, &SKYKNIGHT_VANGUARD).unwrap();
    let s = resolve_top(&attack(&to_attackers(&s), P0, &[knight], P1));
    let soldiers = tokens_named(&s, P0, "Soldier Token");
    assert_eq!(soldiers.len(), 1);
    let soldier = s.object(soldiers[0]).unwrap();
    assert!(soldier.tapped);
    assert!(soldier.is_attacking());
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 18);
}

// ----- Skyrider Patrol --------------------------------------------------------------

/// "At the beginning of combat on your turn, you may pay {G}{U}. When you
/// do, put a +1/+1 counter on another target creature you control, and that
/// creature gains flying until end of turn."
#[test]
fn skyrider_patrol_lifts_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYRIDER_PATROL, BEAR_CUB, FOREST, ISLAND])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lands = vec![
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P0, &ISLAND).unwrap(),
    ];
    let s = advance_until(&s, |s| !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&lands)));
    let s = choose_targets(&s, P0, vec![Target::Object(bear)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
}

// ----- Sliver Hivelord --------------------------------------------------------------

/// "Sliver creatures you control have indestructible."
#[test]
fn sliver_hivelord_makes_slivers_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_HIVELORD, BEAR_CUB])
        .build();
    let hivelord = s.find_on_battlefield(P0, &SLIVER_HIVELORD).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(hivelord, Keyword::Indestructible));
    assert!(!s.has_keyword(bear, Keyword::Indestructible));
}

// ----- Thunderclap Wyvern -----------------------------------------------------------

/// "Other creatures you control with flying get +1/+1."
#[test]
fn thunderclap_wyvern_pumps_other_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDERCLAP_WYVERN, AIR_ELEMENTAL, BEAR_CUB])
        .battlefield(P1, &[AIR_ELEMENTAL])
        .build();
    let wyvern = s.find_on_battlefield(P0, &THUNDERCLAP_WYVERN).unwrap();
    let mine = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let theirs = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, mine), toughness(&s, mine)), (5, 5));
    assert_eq!(power(&s, theirs), 4);
    assert_eq!(power(&s, bear), 2);
    assert_eq!((power(&s, wyvern), toughness(&s, wyvern)), (2, 3));
}

/// "Flash."
#[test]
fn thunderclap_wyvern_has_flash() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[THUNDERCLAP_WYVERN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THUNDERCLAP_WYVERN,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &THUNDERCLAP_WYVERN).is_some());
}

// ----- Tomebound Lich ---------------------------------------------------------------

/// "Whenever this creature enters or deals combat damage to a player, draw
/// a card, then discard a card."
#[test]
fn tomebound_lich_loots_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[TOMEBOUND_LICH, SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &TOMEBOUND_LICH, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn tomebound_lich_loots_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[TOMEBOUND_LICH])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .build();
    let lich = s.find_on_battlefield(P0, &TOMEBOUND_LICH).unwrap();
    let s = resolve_top(&hit_unblocked(&s, lich));
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    // Lifelink.
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
}

// ----- Twinblade Assassins ----------------------------------------------------------

/// "At the beginning of your end step, if a creature died this turn, draw a
/// card."
#[test]
fn twinblade_assassins_draw_after_a_death() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINBLADE_ASSASSINS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn twinblade_assassins_dont_draw_without_a_death() {
    let s = Scenario::new()
        .battlefield(P0, &[TWINBLADE_ASSASSINS])
        .library(P0, &[FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert!(s.player(P0).hand.is_empty());
}

// ----- Vaevictis Asmadi, the Dire ---------------------------------------------------

/// "Whenever Vaevictis Asmadi attacks, for each player, choose target
/// permanent that player controls. Those players sacrifice those
/// permanents. Each player who sacrificed a permanent this way reveals the
/// top card of their library, then puts it onto the battlefield if it's a
/// permanent card."
#[test]
fn vaevictis_asmadi_trades_permanents_for_the_top_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[VAEVICTIS_ASMADI_THE_DIRE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .library(P0, &[AIR_ELEMENTAL])
        .library(P1, &[SHOCK])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &VAEVICTIS_ASMADI_THE_DIRE)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = attack(&to_attackers(&s), P0, &[dragon], P1);
    let skipped = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(bear), Target::Unchosen],
        },
        &ApplyFlags::NONE,
    );
    assert!(skipped.is_err(), "the opponent's permanent must be chosen");
    let s = choose_targets(&s, P0, vec![Target::Object(bear), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let elemental = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    assert_eq!(s.object(elemental).unwrap().controller, P0);
    // A Shock isn't a permanent card: it stays on top.
    assert!(find_in_library(&s, P1, &SHOCK).is_some());
}

/// Ruling: if any player controls no permanents, the ability doesn't have
/// enough legal targets (601.2c: one required target for each player), so it
/// isn't put on the stack (603.3d) and nothing is sacrificed.
#[test]
fn vaevictis_asmadi_with_an_opponent_controlling_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[VAEVICTIS_ASMADI_THE_DIRE, BEAR_CUB])
        .library(P0, &[AIR_ELEMENTAL])
        .build();
    let dragon = s
        .find_on_battlefield(P0, &VAEVICTIS_ASMADI_THE_DIRE)
        .unwrap();
    let s = attack(&to_attackers(&s), P0, &[dragon], P1);
    assert!(s.stack.is_empty(), "no legal target for the opponent");
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_none());
}

// ----- Watcher of the Spheres -------------------------------------------------------

/// "Creature spells with flying you cast cost {1} less to cast. Whenever
/// another creature you control with flying enters, this creature gets
/// +1/+1 until end of turn."
#[test]
fn watcher_of_the_spheres_discounts_and_greets_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHER_OF_THE_SPHERES])
        .hand(P0, &[AIR_ELEMENTAL])
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let watcher = s.find_on_battlefield(P0, &WATCHER_OF_THE_SPHERES).unwrap();
    let s = resolve_top(&cast(&s, P0, &AIR_ELEMENTAL, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &AIR_ELEMENTAL).is_some());
    let s = resolve_top(&s);
    assert_eq!((power(&s, watcher), toughness(&s, watcher)), (3, 3));
}

#[test]
fn watcher_of_the_spheres_doesnt_discount_ground_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHER_OF_THE_SPHERES])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

// ----- Yarok, the Desecrated --------------------------------------------------------

/// "If a permanent entering causes a triggered ability of a permanent you
/// control to trigger, that ability triggers an additional time."
#[test]
fn yarok_doubles_enters_triggers() {
    let s = Scenario::new()
        .battlefield(P0, &[YAROK_THE_DESECRATED, CORPSE_KNIGHT])
        .hand(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 1)
        .build();
    let yarok = s.find_on_battlefield(P0, &YAROK_THE_DESECRATED).unwrap();
    assert!(s.has_keyword(yarok, Keyword::Deathtouch));
    assert!(s.has_keyword(yarok, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert_eq!(stacked_from(&s, "Corpse Knight"), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 18);
}

// ----- Zendikar Incarnate -----------------------------------------------------------

/// "Zendikar Incarnate's power is equal to the number of lands you control."
#[test]
fn zendikar_incarnate_counts_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[ZENDIKAR_INCARNATE, FOREST, MOUNTAIN, FOREST])
        .battlefield(P1, &[FOREST])
        .build();
    let incarnate = s.find_on_battlefield(P0, &ZENDIKAR_INCARNATE).unwrap();
    assert_eq!((power(&s, incarnate), toughness(&s, incarnate)), (3, 4));
}

/// Creeping Trailblazer: "for each Elemental you control" counts Elemental
/// permanents, a noncreature changeling artifact too.
#[test]
fn creeping_trailblazer_counts_a_noncreature_elemental() {
    let s = Scenario::new()
        .battlefield(P0, &[CREEPING_TRAILBLAZER, FIRDOCH_CORE])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let t = s.find_on_battlefield(P0, &CREEPING_TRAILBLAZER).unwrap();
    let power = s.power(t).unwrap();
    let i = ability_index(&s, t, "gets +1/+1");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(t), Some(power + 2), "itself and the Core");
}

/// Vaevictis Asmadi: the revealed permanent cards enter at the same time,
/// so each sees the other enter (rules 603.6a, 608.2e).
#[test]
fn vaevictis_asmadi_brings_the_top_cards_at_once() {
    let watcher = || {
        CardDefinition::creature(OracleId::new("test-watcher"), "Watcher", "{0}", &[], 1, 1)
            .with_ability(
                Ability::triggered(
                    Trigger::enters(ObjectFilter::creature().other()),
                    vec![],
                    Effect::gain_life(1),
                )
                .with_text("Whenever another creature enters, you gain 1 life."),
            )
    };
    let s = Scenario::new()
        .battlefield(P0, &[VAEVICTIS_ASMADI_THE_DIRE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_library(P0, watcher())
        .card_in_library(P1, watcher())
        .build();
    let dragon = bf(&s, P0, &VAEVICTIS_ASMADI_THE_DIRE);
    let bear = Target::Object(bf(&s, P0, &BEAR_CUB));
    let lions = Target::Object(bf(&s, P1, &SAVANNAH_LIONS));
    let s = attack(&to_attackers(&s), P0, &[dragon], P1);
    let s = resolve_top(&choose_targets(&s, P0, vec![bear, lions]));
    assert_eq!(s.stack.len(), 2, "each Watcher sees the other");
}
