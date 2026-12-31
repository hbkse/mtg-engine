//! Behaviour tests for the green cards of the core sets (Alpha to Core Set
//! 2021): each test puts the card in a position and checks it does what its
//! oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn toughness(s: &GameState, id: ObjectId) -> i32 {
    s.toughness(id).unwrap()
}

fn power(s: &GameState, id: ObjectId) -> i32 {
    s.power(id).unwrap()
}

/// Answers a pending card choice with every candidate (the engine doesn't
/// ask when "all" of them go: nothing is pending then).
fn take_all(s: &GameState) -> GameState {
    match &s.pending {
        None => s.clone(),
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => choose(s, *player, candidates.clone()),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Casts a creature from hand paying from the pool and resolves it, leaving
/// its enters trigger (if any) waiting for targets.
fn cast_creature(s: &GameState, card: &OracleId) -> GameState {
    resolve_top(&cast(s, P0, card, vec![], Payment::from_pool()))
}

#[test]
fn acidic_slime_destroys_a_land_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[ACIDIC_SLIME])
        .battlefield(P1, &[FOREST, PACIFISM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = cast_creature(&s, &ACIDIC_SLIME);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    let slime = s.find_on_battlefield(P0, &ACIDIC_SLIME).unwrap();
    assert!(s.has_keyword(slime, Keyword::Deathtouch));
}

#[test]
fn acidic_slime_cant_target_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[ACIDIC_SLIME])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_creature(&s, &ACIDIC_SLIME);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn advocate_of_the_beast_grows_a_beast_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[ADVOCATE_OF_THE_BEAST, GNARLID_COLONY])
        .build();
    let colony = s.find_on_battlefield(P0, &GNARLID_COLONY).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Object(colony)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, colony), 1);
}

#[test]
fn aerial_volley_divides_damage_among_fliers() {
    let s = Scenario::new()
        .hand(P0, &[AERIAL_VOLLEY])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angels: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Serra Angel")
        .map(|o| o.id)
        .collect();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // A creature without flying can't be a target.
    assert!(
        try_cast(
            &s,
            P0,
            &AERIAL_VOLLEY,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AERIAL_VOLLEY,
        vec![
            Target::Object(angels[0]),
            Target::Object(angels[0]),
            Target::Object(angels[1]),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angels[0]).unwrap().damage, 2);
    assert_eq!(s.object(angels[1]).unwrap().damage, 1);
}

#[test]
fn aggressive_urge_pumps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[AGGRESSIVE_URGE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AGGRESSIVE_URGE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(power(&s, lions), 3);
    assert_eq!(toughness(&s, lions), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn an_havva_constable_counts_green_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[AN_HAVVA_CONSTABLE, LLANOWAR_ELVES])
        .battlefield(P1, &[LLANOWAR_ELVES, SAVANNAH_LIONS])
        .build();
    let constable = s.find_on_battlefield(P0, &AN_HAVVA_CONSTABLE).unwrap();
    // Itself and two Elves, plus one.
    assert_eq!(toughness(&s, constable), 4);
    assert_eq!(power(&s, constable), 2);
}

#[test]
fn anaconda_has_swampwalk() {
    let s = Scenario::new().battlefield(P0, &[ANACONDA]).build();
    let anaconda = s.find_on_battlefield(P0, &ANACONDA).unwrap();
    assert!(s.has_keyword(anaconda, Keyword::Swampwalk));
}

#[test]
fn ancient_silverback_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_SILVERBACK])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let ape = s.find_on_battlefield(P0, &ANCIENT_SILVERBACK).unwrap();
    let i = ability_index(&s, ape, "Regenerate");
    let s = resolve_top(&activate(&s, P0, ape, i, vec![], Payment::from_pool()).unwrap());
    let bolt = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(ape)],
            Payment::from_pool(),
        ))
    };
    let s = bolt(&bolt(&s));
    let o = s.object(ape).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(o.damage, 0);
}

#[test]
fn animists_awakening_puts_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ANIMISTS_AWAKENING])
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ANIMISTS_AWAKENING,
        vec![],
        3,
        Payment::from_pool(),
    ));
    // "All land cards": every candidate must be taken.
    let s = take_all(&s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped);
    // The rest goes to the bottom: Swamp is now on top.
    let library = &s.player(P0).library;
    assert_eq!(s.object(library[0]).unwrap().card.name, "Swamp");
    assert_eq!(s.object(library[1]).unwrap().card.name, "Savannah Lions");
}

#[test]
fn animists_awakening_with_spell_mastery_untaps_the_lands() {
    let s = Scenario::new()
        .hand(P0, &[ANIMISTS_AWAKENING])
        .graveyard(P0, &[OPT, SHOCK])
        .library(P0, &[FOREST, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &ANIMISTS_AWAKENING,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = take_all(&s);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn ant_queen_makes_insects() {
    let s = Scenario::new()
        .battlefield(P0, &[ANT_QUEEN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let queen = s.find_on_battlefield(P0, &ANT_QUEEN).unwrap();
    let i = ability_index(&s, queen, "Insect");
    let s = resolve_top(&activate(&s, P0, queen, i, vec![], Payment::from_pool()).unwrap());
    let insects: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name == "Insect Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(insects.len(), 1);
    assert_eq!((power(&s, insects[0]), toughness(&s, insects[0])), (1, 1));
}

/// A stand-in for Arachnus Web (a card named Arachnus Web is all the
/// Spinner looks for).
fn test_web() -> CardDefinition {
    CardDefinition::aura(
        OracleId::new("test-arachnus-web"),
        "Arachnus Web",
        "{2}{G}",
        ObjectFilter::creature(),
    )
}

#[test]
fn arachnus_spinner_puts_a_web_from_the_graveyard_on_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ARACHNUS_SPINNER])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_graveyard(P0, test_web())
        .build();
    let spinner = s.find_on_battlefield(P0, &ARACHNUS_SPINNER).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(spinner, Keyword::Reach));
    let i = ability_index(&s, spinner, "Arachnus Web");
    // Tapping itself pays the cost (it's a Spider).
    let s = activate(
        &s,
        P0,
        spinner,
        i,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![spinner])],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.object(spinner).unwrap().tapped);
    let mut s = resolve_top(&s);
    // Search the graveyard (and not the library), then pick the Web.
    for _ in 0..4 {
        match s.pending.clone() {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => s = choose(&s, P0, candidates),
            // The first option searches the graveyard alone.
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChoiceOf { .. },
                ..
            }) => s = option(&s, P0, 0),
            Some(other) => panic!("unexpected {other:?}"),
            None => break,
        }
    }
    let web = s
        .permanents()
        .find(|o| o.card.name == "Arachnus Web")
        .expect("the Web is on the battlefield");
    assert_eq!(web.attached_to, Some(angel));
}

#[test]
fn arbor_elf_untaps_a_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[ARBOR_ELF])
        .battlefield_tapped(P0, &[FOREST])
        .build();
    let elf = s.find_on_battlefield(P0, &ARBOR_ELF).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, elf, "Untap target Forest");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elf,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
    assert!(s.object(elf).unwrap().tapped);
}

#[test]
fn aurochs_gets_bigger_for_each_other_attacking_aurochs() {
    let s = Scenario::new()
        .battlefield(P0, &[AUROCHS, AUROCHS, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let aurochs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Aurochs")
        .map(|o| o.id)
        .collect();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[aurochs[0], aurochs[1], lions], P1);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    // One other attacking Aurochs each; the Lions don't count.
    assert_eq!(power(&s, aurochs[0]), 3);
    assert_eq!(power(&s, aurochs[1]), 3);
    assert_eq!(toughness(&s, aurochs[0]), 3);
    assert!(s.has_keyword(aurochs[0], Keyword::Trample));
}

#[test]
fn avatar_of_might_costs_six_less_against_a_wider_board() {
    let s = Scenario::new()
        .hand(P0, &[AVATAR_OF_MIGHT])
        .battlefield(
            P1,
            &[
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVATAR_OF_MIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let avatar = s.find_on_battlefield(P0, &AVATAR_OF_MIGHT).unwrap();
    assert!(s.has_keyword(avatar, Keyword::Trample));
}

#[test]
fn avatar_of_might_costs_full_price_otherwise() {
    let s = Scenario::new()
        .hand(P0, &[AVATAR_OF_MIGHT])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(
            P1,
            &[
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
                SAVANNAH_LIONS,
            ],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    assert!(try_cast(&s, P0, &AVATAR_OF_MIGHT, vec![], Payment::from_pool()).is_err());
}

#[test]
fn awakener_druid_animates_a_forest_while_it_remains() {
    let s = Scenario::new()
        .hand(P0, &[AWAKENER_DRUID, LIGHTNING_BOLT])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = cast_creature(&s, &AWAKENER_DRUID);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = resolve_top(&s);
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Treefolk") && c.has_subtype("Forest"));
    assert_eq!(c.colors, vec![Color::Green]);
    assert_eq!((power(&s, forest), toughness(&s, forest)), (4, 5));
    // The Druid leaves: the Forest is just a land again.
    let druid = s.find_on_battlefield(P0, &AWAKENER_DRUID).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(druid)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(forest).unwrap();
    assert!(!c.types.contains(&CardType::Creature));
}

#[test]
fn azusa_allows_three_land_plays() {
    let s = Scenario::new()
        .battlefield(P0, &[AZUSA_LOST_BUT_SEEKING])
        .hand(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .build();
    let s = play_land(
        &play_land(&play_land(&s, P0, &FOREST), P0, &ISLAND),
        P0,
        &SWAMP,
    );
    let plains = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, plains).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn back_to_nature_destroys_all_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[BACK_TO_NATURE])
        .battlefield(P0, &[PACIFISM])
        .battlefield(P1, &[PACIFISM, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &BACK_TO_NATURE, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn barkhide_troll_enters_with_a_counter_and_spends_it_on_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[BARKHIDE_TROLL])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_creature(&s, &BARKHIDE_TROLL);
    let troll = s.find_on_battlefield(P0, &BARKHIDE_TROLL).unwrap();
    assert_eq!(plus_counters(&s, troll), 1);
    assert_eq!(power(&s, troll), 3);
    let i = ability_index(&s, troll, "hexproof");
    let s = resolve_top(&activate(&s, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, troll), 0);
    assert!(s.has_keyword(troll, Keyword::Hexproof));
    // No counter left: the cost can't be paid again.
    assert!(activate(&s, P0, troll, i, vec![], Payment::default()).is_err());
}

#[test]
fn biorhythm_sets_life_totals_to_creature_counts() {
    let s = Scenario::new()
        .hand(P0, &[BIORHYTHM])
        .battlefield(P0, &[SAVANNAH_LIONS, LLANOWAR_ELVES, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &BIORHYTHM, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).life, 2);
    assert_eq!(s.player(P1).life, 1);
}

#[test]
fn birds_of_paradise_adds_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRDS_OF_PARADISE])
        .build();
    let birds = s.find_on_battlefield(P0, &BIRDS_OF_PARADISE).unwrap();
    assert!(s.has_keyword(birds, Keyword::Flying));
    // Ability 0 is flying, 1 the mana ability.
    let s = activate_for_mana(&s, P0, birds, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn bond_beetle_puts_a_counter_on_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[BOND_BEETLE])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_creature(&s, &BOND_BEETLE);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn borderland_ranger_fetches_a_basic_land_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[BORDERLAND_RANGER])
        .library(P0, &[SAVANNAH_LIONS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_creature(&s, &BORDERLAND_RANGER));
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &BORDERLAND_RANGER).is_some());
}

#[test]
fn boundless_realms_fetches_as_many_basics_as_lands_you_control() {
    let s = Scenario::new()
        .hand(P0, &[BOUNDLESS_REALMS])
        .battlefield(P0, &[FOREST, ISLAND])
        .library(P0, &[FOREST, SAVANNAH_LIONS, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNDLESS_REALMS,
        vec![],
        Payment::from_pool(),
    ));
    let (candidates, max) = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards {
                candidates, max, ..
            },
            ..
        }) => (candidates.clone(), *max),
        other => panic!("expected a search, got {other:?}"),
    };
    // Two lands you control: up to two of the three basics.
    assert_eq!((candidates.len(), max), (3, 2));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![forest, swamp]);
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(swamp).unwrap().tapped);
    let lands = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Forest")
        .count();
    assert_eq!(lands, 2);
}

#[test]
fn bountiful_harvest_gains_life_per_land() {
    let s = Scenario::new()
        .hand(P0, &[BOUNTIFUL_HARVEST])
        .battlefield(P0, &[FOREST, ISLAND, SWAMP])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOUNTIFUL_HARVEST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn bramble_creeper_gets_five_power_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRAMBLE_CREEPER])
        .build();
    let creeper = s.find_on_battlefield(P0, &BRAMBLE_CREEPER).unwrap();
    assert_eq!(power(&s, creeper), 0);
    let s = resolve_top(&attack(&s, P0, &[creeper], P1));
    assert_eq!((power(&s, creeper), toughness(&s, creeper)), (5, 3));
}

#[test]
fn bramblecrush_destroys_a_noncreature_permanent_only() {
    let s = Scenario::new()
        .hand(P0, &[BRAMBLECRUSH])
        .battlefield(P1, &[PACIFISM, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BRAMBLECRUSH,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRAMBLECRUSH,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
}

#[test]
fn briarpack_alpha_pumps_a_creature_on_entering_at_instant_speed() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[BRIARPACK_ALPHA])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Flash: cast on the opponent's turn once they pass.
    let s = act(&s, GameAction::pass(P1));
    let s = cast_creature(&s, &BRIARPACK_ALPHA);
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!((power(&s, lions), toughness(&s, lions)), (4, 3));
}

#[test]
fn brightwood_tracker_finds_a_creature_in_the_top_four() {
    let s = Scenario::new()
        .battlefield(P0, &[BRIGHTWOOD_TRACKER])
        .library(P0, &[FOREST, SAVANNAH_LIONS, ISLAND, SWAMP, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .build();
    let tracker = s.find_on_battlefield(P0, &BRIGHTWOOD_TRACKER).unwrap();
    let i = ability_index(&s, tracker, "Look at the top four");
    let s = resolve_top(&activate(&s, P0, tracker, i, vec![], Payment::from_pool()).unwrap());
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    // Serra Angel is fifth: not looked at.
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let library = &s.player(P0).library;
    assert_eq!(s.object(library[0]).unwrap().card.name, "Serra Angel");
    assert_eq!(library.len(), 4);
}

#[test]
fn brindle_boar_sacrifices_for_four_life() {
    let s = Scenario::new().battlefield(P0, &[BRINDLE_BOAR]).build();
    let boar = s.find_on_battlefield(P0, &BRINDLE_BOAR).unwrap();
    let i = ability_index(&s, boar, "You gain 4 life");
    let s = resolve_top(&activate(&s, P0, boar, i, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).life, 24);
    assert!(s.find_in_graveyard(P0, &BRINDLE_BOAR).is_some());
}

/// Attacks with `attacker_card` into two Bear Cubs and returns whether a
/// double block is refused.
fn double_block_refused(attacker_card: OracleId) -> bool {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&attacker_card))
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &attacker_card).unwrap();
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let s = to_blockers(&attack(&s, P0, &[attacker], P1));
    let double = GameAction::declare_blockers(
        P1,
        cubs.iter()
            .map(|c| BlockDeclaration {
                blocker: *c,
                attacker,
            })
            .collect(),
    )
    .build();
    // A single block is fine.
    let _ = block(&s, P1, cubs[0], attacker);
    apply(&s, double, &ApplyFlags::NONE).is_err()
}

#[test]
fn bristling_boar_cant_be_blocked_by_more_than_one_creature() {
    assert!(double_block_refused(BRISTLING_BOAR));
}

#[test]
fn charging_rhino_cant_be_blocked_by_more_than_one_creature() {
    assert!(double_block_refused(CHARGING_RHINO));
}

#[test]
fn landwalkers_reach_and_defender_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                BULL_HIPPO,
                CAT_WARRIORS,
                CANOPY_SPIDER,
                CARNIVOROUS_PLANT,
                CENTAUR_COURSER,
            ],
        )
        .build();
    let id = |card: &OracleId| s.find_on_battlefield(P0, card).unwrap();
    assert!(s.has_keyword(id(&BULL_HIPPO), Keyword::Islandwalk));
    assert!(s.has_keyword(id(&CAT_WARRIORS), Keyword::Forestwalk));
    assert!(s.has_keyword(id(&CANOPY_SPIDER), Keyword::Reach));
    assert!(s.has_keyword(id(&CARNIVOROUS_PLANT), Keyword::Defender));
    assert_eq!(
        (
            power(&s, id(&CENTAUR_COURSER)),
            toughness(&s, id(&CENTAUR_COURSER))
        ),
        (3, 3)
    );
}

#[test]
fn bull_hippo_cant_be_blocked_by_a_player_with_an_island() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BULL_HIPPO])
        .battlefield(P1, &[BEAR_CUB, ISLAND])
        .build();
    let hippo = s.find_on_battlefield(P0, &BULL_HIPPO).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[hippo], P1));
    let action = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: cub,
            attacker: hippo,
        }],
    )
    .build();
    assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
}

#[test]
fn burlfist_oak_grows_when_you_draw() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[BURLFIST_OAK])
        .library(P0, &[FOREST])
        .build();
    let oak = s.find_on_battlefield(P0, &BURLFIST_OAK).unwrap();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!((power(&s, oak), toughness(&s, oak)), (4, 5));
}

#[test]
fn call_of_the_wild_puts_a_revealed_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[CALL_OF_THE_WILD])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let call = s.find_on_battlefield(P0, &CALL_OF_THE_WILD).unwrap();
    let i = ability_index(&s, call, "Reveal the top card");
    let s = resolve_top(&activate(&s, P0, call, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert!(find_in_library(&s, P0, &FOREST).is_some());
}

#[test]
fn call_of_the_wild_mills_a_revealed_noncreature() {
    let s = Scenario::new()
        .battlefield(P0, &[CALL_OF_THE_WILD])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let call = s.find_on_battlefield(P0, &CALL_OF_THE_WILD).unwrap();
    let i = ability_index(&s, call, "Reveal the top card");
    let s = resolve_top(&activate(&s, P0, call, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(find_in_library(&s, P0, &SERRA_ANGEL).is_some());
}

#[test]
fn canopy_stalker_must_be_blocked_if_able() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CANOPY_STALKER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let stalker = s.find_on_battlefield(P0, &CANOPY_STALKER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[stalker], P1));
    let none = GameAction::declare_blockers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let _ = block(&s, P1, cub, stalker);
}

#[test]
fn canopy_stalker_gains_life_for_each_creature_that_died_this_turn() {
    let s = Scenario::new()
        .creatures_died_this_turn(2)
        .battlefield(P0, &[CANOPY_STALKER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let stalker = s.find_on_battlefield(P0, &CANOPY_STALKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(stalker)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // Two earlier deaths and its own.
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn carapace_gives_toughness_and_regenerates_when_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[CARAPACE, LIGHTNING_BOLT])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARAPACE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(toughness(&s, lions), 3);
    let carapace = s.find_on_battlefield(P0, &CARAPACE).unwrap();
    let i = ability_index(&s, carapace, "Regenerate");
    let s = resolve_top(&activate(&s, P0, carapace, i, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &CARAPACE).is_some());
    assert_eq!(toughness(&s, lions), 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    let o = s.object(lions).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn carnivorous_moss_beast_grows_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[CARNIVOROUS_MOSS_BEAST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let beast = s.find_on_battlefield(P0, &CARNIVOROUS_MOSS_BEAST).unwrap();
    let i = ability_index(&s, beast, "+1/+1 counter");
    let s = resolve_top(&activate(&s, P0, beast, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, beast), 1);
    assert_eq!(power(&s, beast), 5);
}

#[test]
fn caustic_caterpillar_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[CAUSTIC_CATERPILLAR])
        .battlefield(P1, &[PACIFISM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let caterpillar = s.find_on_battlefield(P0, &CAUSTIC_CATERPILLAR).unwrap();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let i = ability_index(&s, caterpillar, "Destroy target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            caterpillar,
            i,
            vec![Target::Object(pacifism)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
    assert!(s.find_in_graveyard(P0, &CAUSTIC_CATERPILLAR).is_some());
}

#[test]
fn cavalier_of_thorns_puts_a_land_from_the_top_five_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[CAVALIER_OF_THORNS])
        .library(
            P0,
            &[SAVANNAH_LIONS, FOREST, ISLAND, OPT, SHOCK, SERRA_ANGEL],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_creature(&s, &CAVALIER_OF_THORNS));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
    for card in [SAVANNAH_LIONS, FOREST, OPT, SHOCK] {
        assert!(s.find_in_graveyard(P0, &card).is_some());
    }
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 1);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Serra Angel");
}

#[test]
fn cavalier_of_thorns_exiles_itself_to_put_a_card_on_top() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_THORNS])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cavalier = s.find_on_battlefield(P0, &CAVALIER_OF_THORNS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(cavalier)],
        Payment::from_pool(),
    ));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = option(&resolve_top(&s), P0, 1);
    exiled(&s, &CAVALIER_OF_THORNS);
    let library = &s.player(P0).library;
    assert_eq!(s.object(library[0]).unwrap().card.name, "Savannah Lions");
}

#[test]
fn cavalier_of_thorns_declining_to_exile_leaves_the_graveyard_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[CAVALIER_OF_THORNS])
        .graveyard(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[HEROS_DOWNFALL])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cavalier = s.find_on_battlefield(P0, &CAVALIER_OF_THORNS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROS_DOWNFALL,
        vec![Target::Object(cavalier)],
        Payment::from_pool(),
    ));
    let lions = s.find_in_graveyard(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.find_in_graveyard(P0, &CAVALIER_OF_THORNS).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn choke_keeps_islands_tapped_during_untap_steps() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[CHOKE])
        .battlefield_tapped(P0, &[ISLAND, FOREST])
        .library(P0, &[FOREST])
        .build();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert!(s.object(island).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn hurricane_hits_fliers_and_every_player() {
    let s = Scenario::new()
        .hand(P0, &[HURRICANE])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &HURRICANE, vec![], 2, Payment::from_pool()));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
}

#[test]
fn foxfire_untaps_an_attacker_and_prevents_its_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .turn(2)
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[FOXFIRE])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FOXFIRE,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    // "Draw a card at the beginning of the next turn's upkeep."
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn elderscale_wurm_sets_life_to_seven_and_keeps_it_there() {
    let s = Scenario::new()
        .life(P0, 3)
        .hand(P0, &[ELDERSCALE_WURM, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 7)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELDERSCALE_WURM,
        vec![],
        Payment::from_pool().with_pool(vec![0, 1, 2, 3, 4, 5, 6]),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 7);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 7);
}

#[test]
fn ground_seal_draws_a_card_as_it_enters() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[GROUND_SEAL])
        .library(P0, &[FOREST])
        .build();
    let s = cast(&s, P0, &GROUND_SEAL, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn gaeas_revenge_cant_be_countered() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 7)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[GAEAS_REVENGE])
        .hand(P1, &[CANCEL])
        .build();
    let s = cast(&s, P0, &GAEAS_REVENGE, vec![], Payment::from_pool());
    let revenge = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(revenge)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GAEAS_REVENGE).is_some());
}

/// Fastbond: any number of lands, 1 damage for each after the first.
#[test]
fn fastbond_plays_any_number_of_lands_for_a_price() {
    let s = Scenario::new()
        .battlefield(P0, &[FASTBOND])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(s.stack.is_empty(), "the first land is free");
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    assert_eq!(s.player(P0).life, 18);
    assert_eq!(s.lands_played_this_turn(P0), 3);
}

/// Rites of Flourishing: each player draws an extra card in their draw step
/// and may play an extra land.
#[test]
fn rites_of_flourishing_gives_each_player_a_card_and_a_land() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P1, &[RITES_OF_FLOURISHING])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert_eq!(s.lands_allowed_per_turn(P0), 2);
    assert_eq!(s.lands_allowed_per_turn(P1), 2);
    let hand = s.player(P0).hand.len();
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Upwelling: every player's mana stays from step to step.
#[test]
fn upwelling_keeps_every_players_mana() {
    let s = Scenario::new()
        .battlefield(P1, &[UPWELLING])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Blue), 1);
}

/// Berserk: doubles power and gives trample, only before combat damage; a
/// creature that attacked is destroyed at the next end step.
#[test]
fn berserk_doubles_power_and_kills_an_attacker_at_end_of_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Green, 2)
        .hand(P0, &[BERSERK, BERSERK])
        .battlefield(P0, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let power = s.power(bear).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BERSERK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(2 * power));
    assert!(s.has_keyword(bear, Keyword::Trample));
    let s = advance_until(&s, |s| s.turn.step == Step::CombatDamage);
    assert!(
        try_cast(
            &s,
            P0,
            &BERSERK,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "not in the combat damage step"
    );
    assert_eq!(s.player(P1).life, 20 - 2 * power);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Combat -----

/// Passes until the defending player is asked for blockers.
fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn blocks(s: &GameState, pairs: &[(ObjectId, ObjectId)]) -> GameState {
    act(
        s,
        GameAction::declare_blockers(
            P1,
            pairs
                .iter()
                .map(|(blocker, attacker)| BlockDeclaration {
                    blocker: *blocker,
                    attacker: *attacker,
                })
                .collect(),
        )
        .build(),
    )
}

/// Resolves the stack's triggers, then passes to the end of combat step and
/// resolves what triggers there.
fn through_end_of_combat(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let mut s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.pending.is_none()
    });
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

#[test]
fn thicket_basilisk_destroys_non_wall_creatures_blocking_it_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[THICKET_BASILISK])
        .battlefield(P1, &[BEAR_CUB, WALL_OF_JUNK])
        .build();
    let basilisk = s.find_on_battlefield(P0, &THICKET_BASILISK).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let s = to_blockers(&attack(&s, P0, &[basilisk], P1));
    let s = blocks(&s, &[(bear, basilisk), (wall, basilisk)]);
    // Rule 509.3d: once for the Bear Cub, not for the Wall (Wall of Junk's
    // own "blocks" trigger is the other one).
    let basilisk_triggers = s
        .stack
        .iter()
        .filter(|e| e.source_object() == basilisk)
        .count();
    assert_eq!(basilisk_triggers, 1);
    let s = through_end_of_combat(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn thicket_basilisk_destroys_the_non_wall_creature_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .permanent(P0, sturdy())
        .battlefield(P1, &[THICKET_BASILISK])
        .build();
    let sturdy = s.find_on_battlefield_named(P0, "Sturdy").unwrap();
    let basilisk = s.find_on_battlefield(P1, &THICKET_BASILISK).unwrap();
    let s = to_blockers(&attack(&s, P0, &[sturdy], P1));
    let s = blocks(&s, &[(basilisk, sturdy)]);
    // Rule 509.3b: "blocks a non-Wall creature".
    assert_eq!(s.stack.len(), 1);
    let s = through_end_of_combat(&s);
    // It survived the 2 combat damage, not the delayed trigger.
    assert!(in_graveyard(&s, P0, "Sturdy"));
    assert!(s.find_on_battlefield(P1, &THICKET_BASILISK).is_some());
}

#[test]
fn cockatrice_destroys_a_blocker_that_survived_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[COCKATRICE])
        .permanent(P1, sturdy().with_keywords(&[Keyword::Reach]))
        .build();
    let cockatrice = s.find_on_battlefield(P0, &COCKATRICE).unwrap();
    let sturdy = s.find_on_battlefield_named(P1, "Sturdy").unwrap();
    let s = to_blockers(&attack(&s, P0, &[cockatrice], P1));
    let s = blocks(&s, &[(sturdy, cockatrice)]);
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && s.pending.is_none()
    });
    // The 1/4 survived the 2 damage; the delayed trigger is waiting.
    assert!(s.find_on_battlefield_named(P1, "Sturdy").is_some());
    let s = resolve_top(&s);
    assert!(in_graveyard(&s, P1, "Sturdy"));
}

/// A green 1/4 that survives the combat damage these cards deal.
fn sturdy() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sturdy"),
        "Sturdy",
        "{1}{G}",
        &["Test"],
        1,
        4,
    )
}

fn in_graveyard(s: &GameState, player: PlayerId, name: &str) -> bool {
    s.player(player)
        .graveyard
        .iter()
        .any(|c| s.object(*c).is_some_and(|o| o.card.name == name))
}

/// Attacks with `attacker`, has `blocker` block it and assigns all its
/// damage to P1 as though it weren't blocked.
fn unblocked_damage(attacker_card: OracleId) -> GameState {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, std::slice::from_ref(&attacker_card))
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let attacker = s.find_on_battlefield(P0, &attacker_card).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[attacker], P1));
    let s = blocks(&s, &[(bear, attacker)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        amount,
        as_though_unblocked: Some(to),
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected the as-though-unblocked choice, got {:?}",
            s.pending
        );
    };
    act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment { target: to, amount }],
        },
    )
}

/// Protean Hydra: 3 damage is prevented and removes 3 +1/+1 counters; each
/// counter removed triggers once (603.2c), and at the next end step each
/// puts two counters back.
#[test]
fn protean_hydra_trades_damage_for_counters_and_regrows_them() {
    let s = Scenario::new()
        .battlefield(P0, &[PROTEAN_HYDRA])
        .counters(P0, &PROTEAN_HYDRA, CounterKind::PlusOnePlusOne, 5)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let hydra = s.find_on_battlefield(P0, &PROTEAN_HYDRA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(hydra).unwrap().damage, 0);
    assert_eq!(plus_counters(&s, hydra), 2);
    assert_eq!(s.stack.len(), 3, "one trigger per counter removed");
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(plus_counters(&s, hydra), 8);
}

#[test]
fn pride_of_lions_assigns_its_damage_as_though_it_werent_blocked() {
    let s = unblocked_damage(PRIDE_OF_LIONS);
    assert_eq!(s.player(P1).life, 16);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn thorn_elemental_assigns_its_damage_as_though_it_werent_blocked() {
    let s = unblocked_damage(THORN_ELEMENTAL);
    assert_eq!(s.player(P1).life, 13);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn rhox_assigns_its_damage_as_though_it_werent_blocked_and_regenerates() {
    let s = unblocked_damage(RHOX);
    assert_eq!(s.player(P1).life, 15);
    let rhox = s.find_on_battlefield(P0, &RHOX).unwrap();
    assert_eq!(s.object(rhox).unwrap().damage, 2);
    let s = Scenario::new()
        .battlefield(P0, &[RHOX, FOREST, FOREST, FOREST])
        .build();
    let rhox = s.find_on_battlefield(P0, &RHOX).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = act(
        &s,
        GameAction::activate(P0, rhox, ability_index(&s, rhox, "Regenerate"))
            .payment(Payment::tap(&forests))
            .build(),
    );
    let s = resolve_top(&s);
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&rhox)
                && matches!(e.kind, ContinuousEffectKind::RegenerationShield))
    );
}

/// Rules 302.6 / 702.10b: "enchanted creature can attack as though it had
/// haste": it attacks the turn it came under its controller's control, but
/// its {T} abilities still can't be activated.
#[test]
fn instill_energy_lets_a_summoning_sick_creature_attack() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB, INSTILL_ENERGY])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAR_CUB,
        vec![],
        Payment::tap(&forests[..2]),
    ));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let before = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(matches!(
        apply(
            &before,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: bear,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        ),
        Err(InvalidAction::IllegalAttacker { .. })
    ));
    let s = cast(
        &s,
        P0,
        &INSTILL_ENERGY,
        vec![Target::Object(bear)],
        Payment::tap(&forests[2..]),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bear], P1);
    assert!(s.object(bear).unwrap().is_attacking());
    // {0}: untap it, once, during this turn.
    let aura = s.find_on_battlefield(P0, &INSTILL_ENERGY).unwrap();
    let s = act(
        &s,
        GameAction::activate(P0, aura, ability_index(&s, aura, "Untap")).build(),
    );
    let s = resolve_top(&s);
    assert!(!s.object(bear).unwrap().tapped);
    assert!(
        apply(
            &s,
            GameAction::activate(P0, aura, ability_index(&s, aura, "Untap")).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn predatory_rampage_pumps_and_makes_each_opposing_creature_block() {
    let s = Scenario::new()
        .hand(P0, &[PREDATORY_RAMPAGE])
        .battlefield(P0, &[BEAR_CUB, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREDATORY_RAMPAGE,
        vec![],
        Payment::tap(&forests),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert_eq!(s.power(theirs), Some(2));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[bear], P1));
    // Rule 509.1c: their creature must block.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = blocks(&s, &[(theirs, bear)]);
    assert!(s.object(bear).unwrap().blocked);
}

/// Casts `card` (paid with green mana), after a Lightning Bolt to the
/// opponent if `thirsty`; returns the permanent's +1/+1 counters.
fn bloodthirst_counters(card: &OracleId, thirsty: bool) -> u32 {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, card.clone()])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = if thirsty {
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ))
    } else {
        s
    };
    let s = resolve_top(&cast(&s, P0, card, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, card).unwrap();
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

// ----- Craw Giant, Wolverine Pack ---------------------------------------------------

/// "Rampage 2": blocked by two creatures, +2/+2 (Craw Giant also has
/// trample).
#[test]
fn craw_giant_rampages() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAW_GIANT])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let giant = s.find_on_battlefield(P0, &CRAW_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = [BEAR_CUB, SAVANNAH_LIONS]
        .iter()
        .map(|b| BlockDeclaration {
            blocker: s.find_on_battlefield(P1, b).unwrap(),
            attacker: giant,
        })
        .collect();
    let s = resolve_top(&act(&s, GameAction::declare_blockers(P1, blocks).build()));
    assert_eq!(s.power(giant), Some(8));
    assert_eq!(s.toughness(giant), Some(6));
}

// ----- Bloodthirst creatures ------------------------------------------------------

/// "Bloodthirst N": N +1/+1 counters if an opponent was dealt damage this
/// turn.
#[test]
fn green_bloodthirst_creatures() {
    for (card, n) in [(LURKING_CROCODILE, 1), (CARNAGE_WURM, 3)] {
        assert_eq!(bloodthirst_counters(&card, false), 0, "{card}");
        assert_eq!(bloodthirst_counters(&card, true), n, "{card}");
    }
}

// ----- Renown creatures -----------------------------------------------------------------

/// "Renown N": after combat damage to a player, N +1/+1 counters and
/// renowned; each keeps its other keyword.
#[test]
fn green_renown_creatures() {
    for (card, n, keyword) in [
        (PHARIKAS_DISCIPLE, 1, Some(Keyword::Deathtouch)),
        (RHOX_MAULERS, 2, Some(Keyword::Trample)),
        (UNDERCITY_TROLL, 1, None),
        (HONORED_HIERARCH, 1, None),
        (OUTLAND_COLOSSUS, 6, None),
        (VALERON_WARDENS, 2, None),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .unknown_library(P0, 2)
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        if let Some(k) = keyword {
            assert!(s.has_keyword(id, k), "{card}");
        }
        let s = resolve_top(&hit_unblocked(&s, id));
        assert!(is_renowned(&s, id), "{card}");
        let counters = s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
        assert_eq!(counters, n, "{card}");
    }
}

// ----- Honored Hierarch -----------------------------------------------------------------

/// "As long as this creature is renowned, it has vigilance and '{T}: Add
/// one mana of any color.'"
#[test]
fn honored_hierarch_taps_for_mana_once_renowned() {
    let s = Scenario::new().battlefield(P0, &[HONORED_HIERARCH]).build();
    let hierarch = s.find_on_battlefield(P0, &HONORED_HIERARCH).unwrap();
    assert!(!s.has_keyword(hierarch, Keyword::Vigilance));
    assert_eq!(s.abilities_of(hierarch).len(), 3, "renown and two grants");
    let s = resolve_top(&hit_unblocked(&s, hierarch));
    assert!(s.has_keyword(hierarch, Keyword::Vigilance));
    // It has the granted keyword and mana ability too.
    assert_eq!(s.abilities_of(hierarch).len(), 5);
}

// ----- Valeron Wardens -----------------------------------------------------------------

/// "Whenever a creature you control becomes renowned, draw a card."
#[test]
fn valeron_wardens_draws_for_each_renowned_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VALERON_WARDENS, RHOX_MAULERS])
        .unknown_library(P0, 3)
        .build();
    let maulers = s.find_on_battlefield(P0, &RHOX_MAULERS).unwrap();
    let s = resolve_top(&hit_unblocked(&s, maulers));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Outland Colossus -----------------------------------------------------------------

/// "This creature can't be blocked by more than one creature."
#[test]
fn outland_colossus_cant_be_double_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[OUTLAND_COLOSSUS])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let colossus = s.find_on_battlefield(P0, &OUTLAND_COLOSSUS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[colossus], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks: Vec<BlockDeclaration> = [BEAR_CUB, SAVANNAH_LIONS]
        .iter()
        .map(|b| BlockDeclaration {
            blocker: s.find_on_battlefield(P1, b).unwrap(),
            attacker: colossus,
        })
        .collect();
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks.clone()).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, blocks[..1].to_vec()).build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

// ----- Undercity Troll -----------------------------------------------------------------

/// "{2}{G}: Regenerate this creature."
#[test]
fn undercity_troll_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[UNDERCITY_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let troll = s.find_on_battlefield(P0, &UNDERCITY_TROLL).unwrap();
    let index = ability_index(&s, troll, "Regenerate");
    let s = activate(&s, P0, troll, index, vec![], Payment::from_pool()).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .add_to(&resolve_top(&s));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &UNDERCITY_TROLL).is_some());
    assert!(s.object(troll).unwrap().tapped);
}

/// Skinshifter: "{G}: Choose one. Activate only once each turn. • ... a
/// Rhino with base power and toughness 4/4 and gains trample ..."
#[test]
fn skinshifter_becomes_a_rhino_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SKINSHIFTER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let shifter = s.find_on_battlefield(P0, &SKINSHIFTER).unwrap();
    let rhino = |s: &GameState| {
        apply(
            s,
            GameAction::activate(P0, shifter, 0).mode(0).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&rhino(&s).unwrap());
    assert_eq!(s.power(shifter), Some(4));
    assert!(s.has_keyword(shifter, Keyword::Trample));
    assert!(rhino(&s).is_err(), "only once each turn");
}

/// Arachnus Web: "Enchanted creature can't attack or block, and its
/// activated abilities can't be activated." Mana abilities included.
#[test]
fn arachnus_web_stops_mana_abilities() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .attached(P0, &ARACHNUS_WEB, P1, &LLANOWAR_ELVES)
        .active_player(P1)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    assert!(activate(&s, P1, elves, 0, vec![], Payment::from_pool()).is_err());
}

/// Savage Summoning: "The next creature spell you cast this turn can be
/// cast as though it had flash. That spell can't be countered. That
/// creature enters with an additional +1/+1 counter on it."
#[test]
fn savage_summoning_flashes_in_the_next_creature_with_a_counter() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SAVAGE_SUMMONING, BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    assert!(
        cast_from(&s, P0, bear, vec![], Payment::from_pool()).is_err(),
        "not at instant speed yet"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SAVAGE_SUMMONING,
        vec![],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P1));
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert!(s.next_spell_effects.is_empty(), "all three used up");
    let s = resolve_top(&s);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(bear)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Only the next one.
    let s = act(&s, GameAction::pass(P1));
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

/// Fertile Ground: "Whenever enchanted land is tapped for mana, its
/// controller adds an additional one mana of any color": the color is the
/// player's choice as the land is tapped.
#[test]
fn fertile_ground_adds_a_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &FERTILE_GROUND, P0, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, forest, 0)
            .payment(Payment {
                additional: vec![AdditionalCost::TriggeredManaChoice {
                    source: forest,
                    mana: vec![ManaType::Blue],
                }],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(
        s.stack.is_empty(),
        "a triggered mana ability doesn't use the stack"
    );
}

/// Channel: "Until end of turn, any time you could activate a mana ability,
/// you may pay 1 life. If you do, add {C}." The player's mana ability pays
/// for a spell, once per {C}.
#[test]
fn channel_turns_life_into_mana() {
    let s = Scenario::new()
        .hand(P0, &[CHANNEL, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &CHANNEL, vec![], Payment::from_pool()));
    let channel = *s.command.last().unwrap();
    let life = ManaSource::new(channel, 0, None);
    let payment = Payment {
        mana_sources: vec![life.clone(), life.clone(), life],
        ..Payment::default()
    };
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], payment);
    assert_eq!(s.player(P0).life, 17);
    assert_eq!(s.stack.len(), 1);
}

// ----- Chord of Calling – Dryad Greenseeker -----

/// The cards of a pending card choice.
fn card_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

/// Chord of Calling: "Convoke"; "Search your library for a creature card
/// with mana value X or less, put it onto the battlefield, then shuffle."
#[test]
fn chord_of_calling_puts_a_creature_with_mana_value_x_or_less_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[CHORD_OF_CALLING])
        .battlefield(P0, &[BEAR_CUB])
        .library(P0, &[SERRA_ANGEL, SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // X = 2: {2}{G}{G}{G}, the Bear Cub convoking for one of it.
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_x(&s, P0, &CHORD_OF_CALLING, vec![], 2, payment));
    assert!(s.object(cub).unwrap().tapped);
    // Serra Angel (mana value 5) can't be found.
    assert_eq!(card_candidates(&s).len(), 2);
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

/// Chub Toad: "Whenever this creature blocks or becomes blocked, it gets
/// +2/+2 until end of turn."
#[test]
fn chub_toad_grows_once_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CHUB_TOAD])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let toad = s.find_on_battlefield(P0, &CHUB_TOAD).unwrap();
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[toad], P1));
    let s = blocks(&s, &[(cubs[0], toad), (cubs[1], toad)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((power(&s, toad), toughness(&s, toad)), (3, 3));
}

#[test]
fn chub_toad_grows_when_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[CHUB_TOAD])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let toad = s.find_on_battlefield(P1, &CHUB_TOAD).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = resolve_top(&blocks(&s, &[(toad, cub)]));
    assert_eq!((power(&s, toad), toughness(&s, toad)), (3, 3));
}

/// Civic Wayfinder: "When this creature enters, you may search your library
/// for a basic land card, reveal it, put it into your hand, then shuffle."
#[test]
fn civic_wayfinder_fetches_a_basic_land_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[CIVIC_WAYFINDER])
        .library(P0, &[SAVANNAH_LIONS, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_creature(&s, &CIVIC_WAYFINDER));
    let s = option(&s, P0, 1);
    assert_eq!(card_candidates(&s).len(), 1);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Collective Unconscious: "Draw a card for each creature you control."
#[test]
fn collective_unconscious_draws_per_creature_you_control() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTIVE_UNCONSCIOUS])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLLECTIVE_UNCONSCIOUS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Colossal Dreadmaw, Craw Wurm, Daggerback Basilisk, Deadly Recluse:
/// keywords and printed P/T.
#[test]
fn core_green_vanilla_and_keyword_creatures() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                COLOSSAL_DREADMAW,
                CRAW_WURM,
                DAGGERBACK_BASILISK,
                DEADLY_RECLUSE,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    assert!(s.has_keyword(id(&COLOSSAL_DREADMAW), Keyword::Trample));
    assert_eq!(power(&s, id(&CRAW_WURM)), 6);
    assert_eq!(toughness(&s, id(&CRAW_WURM)), 4);
    assert!(s.has_keyword(id(&DAGGERBACK_BASILISK), Keyword::Deathtouch));
    let recluse = id(&DEADLY_RECLUSE);
    assert!(s.has_keyword(recluse, Keyword::Reach));
    assert!(s.has_keyword(recluse, Keyword::Deathtouch));
}

/// Colossal Majesty: "At the beginning of your upkeep, if you control a
/// creature with power 4 or greater, draw a card."
fn colossal_majesty_upkeep(creature: &OracleId) -> GameState {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[COLOSSAL_MAJESTY, creature.clone()])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

#[test]
fn colossal_majesty_draws_with_a_big_creature() {
    let s = colossal_majesty_upkeep(&CRAW_WURM);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn colossal_majesty_doesnt_trigger_without_a_big_creature() {
    let s = colossal_majesty_upkeep(&BEAR_CUB);
    assert!(s.stack.is_empty());
}

/// Commune with Nature: "Look at the top five cards of your library. You
/// may reveal a creature card from among them and put it into your hand.
/// Put the rest on the bottom of your library in any order."
#[test]
fn commune_with_nature_takes_a_creature_from_the_top_five() {
    let s = Scenario::new()
        .hand(P0, &[COMMUNE_WITH_NATURE])
        .library(
            P0,
            &[FOREST, BEAR_CUB, SWAMP, SAVANNAH_LIONS, ISLAND, MOUNTAIN],
        )
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COMMUNE_WITH_NATURE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(card_candidates(&s).len(), 2, "the two creatures");
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    // Rule 401.4: the rest go to the bottom in the order chosen.
    let rest: Vec<ObjectId> = [FOREST, SWAMP, SAVANNAH_LIONS, ISLAND]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, rest.clone());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 5);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Mountain");
    let mut bottom = library[1..].to_vec();
    bottom.sort();
    let mut rest = rest;
    rest.sort();
    assert_eq!(bottom, rest);
}

/// Compost: "Whenever a black card is put into an opponent's graveyard
/// from anywhere, you may draw a card."
#[test]
fn compost_draws_when_a_black_card_goes_to_an_opponents_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[COMPOST])
        .battlefield(P1, &[DRUDGE_SKELETONS, BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let skeletons = s.find_on_battlefield(P1, &DRUDGE_SKELETONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bolt = |s: &GameState, at: ObjectId| {
        resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(at)],
            Payment::from_pool(),
        ))
    };
    // A green card: nothing.
    let s = bolt(&s, cub);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty());
    let s = bolt(&s, skeletons);
    assert_eq!(s.stack.len(), 1);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn compost_ignores_black_cards_going_to_your_own_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[COMPOST, DRUDGE_SKELETONS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let skeletons = s.find_on_battlefield(P0, &DRUDGE_SKELETONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(skeletons)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &DRUDGE_SKELETONS).is_some());
    assert!(s.stack.is_empty());
}

/// Conclave Naturalists: "When this creature enters, you may destroy target
/// artifact or enchantment."
#[test]
fn conclave_naturalists_may_destroy_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[CONCLAVE_NATURALISTS])
        .battlefield(P1, &[JUGGERNAUT, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let juggernaut = s.find_on_battlefield(P1, &JUGGERNAUT).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_creature(&s, &CONCLAVE_NATURALISTS);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(juggernaut)]));
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &JUGGERNAUT).is_some());
}

/// Creeping Mold: "Destroy target artifact, enchantment, or land."
#[test]
fn creeping_mold_destroys_a_land_but_not_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[CREEPING_MOLD])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CREEPING_MOLD,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &CREEPING_MOLD,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Crumble: "Destroy target artifact. It can't be regenerated. That
/// artifact's controller gains life equal to its mana value."
#[test]
fn crumble_destroys_an_artifact_and_its_controller_gains_its_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[CRUMBLE])
        .battlefield(P1, &[JUGGERNAUT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let juggernaut = s.find_on_battlefield(P1, &JUGGERNAUT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRUMBLE,
        vec![Target::Object(juggernaut)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &JUGGERNAUT).is_some());
    assert_eq!(s.player(P1).life, 24);
    assert_eq!(s.player(P0).life, 20);
}

/// Cudgel Troll: "{G}: Regenerate this creature."
#[test]
fn cudgel_troll_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[CUDGEL_TROLL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let troll = s.find_on_battlefield(P0, &CUDGEL_TROLL).unwrap();
    let i = ability_index(&s, troll, "Regenerate");
    let s = resolve_top(&activate(&s, P0, troll, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(troll)],
        Payment::from_pool(),
    ));
    let o = s.object(troll).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(o.damage, 0);
}

/// Cultivate: "Search your library for up to two basic land cards, reveal
/// those cards, put one onto the battlefield tapped and the other into your
/// hand, then shuffle."
#[test]
fn cultivate_puts_one_land_onto_the_battlefield_and_one_in_hand() {
    let s = Scenario::new()
        .hand(P0, &[CULTIVATE])
        .library(P0, &[FOREST, BEAR_CUB, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &CULTIVATE, vec![], Payment::from_pool()));
    assert_eq!(card_candidates(&s).len(), 2);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Declare Dominance: "Target creature gets +3/+3 until end of turn. All
/// creatures able to block it this turn do so."
#[test]
fn declare_dominance_pumps_and_lures() {
    let s = Scenario::new()
        .hand(P0, &[DECLARE_DOMINANCE])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[LLANOWAR_ELVES, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let elves = s.find_all_on_battlefield(P1, &LLANOWAR_ELVES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DECLARE_DOMINANCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (5, 5));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[cub, lions], P1));
    let declare = |pairs: &[(ObjectId, ObjectId)]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                pairs
                    .iter()
                    .map(|(blocker, attacker)| BlockDeclaration {
                        blocker: *blocker,
                        attacker: *attacker,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    // Rule 509.1c: every creature able to block it must.
    assert!(declare(&[]).is_err());
    assert!(declare(&[(elves[0], cub), (elves[1], lions)]).is_err());
    assert!(declare(&[(elves[0], cub), (elves[1], cub)]).is_ok());
}

/// Desert Twister: "Destroy target permanent."
#[test]
fn desert_twister_destroys_any_permanent() {
    let s = Scenario::new()
        .hand(P0, &[DESERT_TWISTER])
        .battlefield(P1, &[PACIFISM])
        .mana(P0, ManaType::Green, 6)
        .build();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DESERT_TWISTER,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &PACIFISM).is_some());
}

/// Doubling Chant: "For each creature you control, you may search your
/// library for a creature card with the same name as that creature. Put
/// those cards onto the battlefield, then shuffle."
#[test]
fn doubling_chant_finds_a_namesake_for_each_creature() {
    let s = Scenario::new()
        .hand(P0, &[DOUBLING_CHANT])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[BEAR_CUB, BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &DOUBLING_CHANT, vec![], Payment::from_pool()));
    // Not the Elves: nothing you control is named that.
    assert_eq!(card_candidates(&s).len(), 3);
    let cubs: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .collect();
    // Only one Bear Cub on the battlefield to match.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: cubs.clone(),
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![cubs[0], lions]);
    assert_eq!(s.find_all_on_battlefield(P0, &BEAR_CUB).len(), 2);
    assert_eq!(s.find_all_on_battlefield(P0, &SAVANNAH_LIONS).len(), 2);
}

/// Drowsing Tyrannodon: "Defender"; "As long as you control a creature with
/// power 4 or greater, this creature can attack as though it didn't have
/// defender."
fn tyrannodon_attacks(other: &OracleId) -> bool {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DROWSING_TYRANNODON, other.clone()])
        .build();
    let dino = s.find_on_battlefield(P0, &DROWSING_TYRANNODON).unwrap();
    assert!(s.has_keyword(dino, Keyword::Defender));
    apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: dino,
                target: AttackTarget::Player(P1),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn drowsing_tyrannodon_attacks_only_with_a_big_friend() {
    assert!(!tyrannodon_attacks(&BEAR_CUB));
    assert!(tyrannodon_attacks(&CRAW_WURM));
}

/// Druid of Horns: "Whenever you cast an Aura spell that targets this
/// creature, create a 3/3 green Beast creature token."
#[test]
fn druid_of_horns_makes_a_beast_when_enchanted() {
    let s = Scenario::new()
        .battlefield(P0, &[DRUID_OF_HORNS, BEAR_CUB])
        .hand(P0, &[PACIFISM, PACIFISM])
        .mana(P0, ManaType::White, 4)
        .build();
    let druid = s.find_on_battlefield(P0, &DRUID_OF_HORNS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // An Aura on another creature: nothing.
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(druid)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let beasts = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Beast Token")
        .count();
    assert_eq!(beasts, 1);
}

/// Dryad Greenseeker: "{T}: Look at the top card of your library. If it's a
/// land card, you may reveal it and put it into your hand."
fn greenseeker_with_top(top: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_GREENSEEKER])
        .library(P0, &[top.clone(), SWAMP])
        .build();
    let dryad = s.find_on_battlefield(P0, &DRYAD_GREENSEEKER).unwrap();
    let i = ability_index(&s, dryad, "Look at the top card");
    resolve_top(&activate(&s, P0, dryad, i, vec![], Payment::default()).unwrap())
}

#[test]
fn dryad_greenseeker_takes_a_land_on_top() {
    let s = greenseeker_with_top(&FOREST);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn dryad_greenseeker_leaves_a_nonland_on_top() {
    let s = greenseeker_with_top(&BEAR_CUB);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![])
    } else {
        s
    };
    assert!(s.player(P0).hand.is_empty());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Bear Cub");
}

// ----- Dryad's Favor – Elvish Warrior -----

#[test]
fn dryads_favor_gives_forestwalk() {
    let s = Scenario::new()
        .hand(P0, &[DRYADS_FAVOR])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(cub, Keyword::Forestwalk));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRYADS_FAVOR,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Forestwalk));
}

#[test]
fn dungrove_elder_counts_your_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNGROVE_ELDER, FOREST, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let elder = s.find_on_battlefield(P0, &DUNGROVE_ELDER).unwrap();
    assert_eq!(power(&s, elder), 3);
    assert_eq!(toughness(&s, elder), 3);
    assert!(s.has_keyword(elder, Keyword::Hexproof));
}

/// Durkwood Boars, Duskdale Wurm, Elvish Archers, Elvish Warrior: keywords
/// and printed P/T.
#[test]
fn core_green_vanilla_elves_and_beasts() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DURKWOOD_BOARS,
                DUSKDALE_WURM,
                ELVISH_ARCHERS,
                ELVISH_WARRIOR,
            ],
        )
        .build();
    let id = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    assert_eq!(power(&s, id(&DURKWOOD_BOARS)), 4);
    assert_eq!(toughness(&s, id(&DURKWOOD_BOARS)), 4);
    assert!(s.has_keyword(id(&DUSKDALE_WURM), Keyword::Trample));
    assert_eq!(power(&s, id(&DUSKDALE_WURM)), 7);
    assert!(s.has_keyword(id(&ELVISH_ARCHERS), Keyword::FirstStrike));
    assert_eq!(toughness(&s, id(&ELVISH_ARCHERS)), 1);
    assert_eq!(power(&s, id(&ELVISH_WARRIOR)), 2);
    assert_eq!(toughness(&s, id(&ELVISH_WARRIOR)), 3);
}

#[test]
fn early_harvest_untaps_the_target_players_basic_lands() {
    let s = Scenario::new()
        .hand(P0, &[EARLY_HARVEST])
        .battlefield_tapped(P0, &[FOREST, SNOW_COVERED_FOREST, THORNWOOD_FALLS])
        .battlefield_tapped(P1, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EARLY_HARVEST,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let tapped = |p: PlayerId, c: &OracleId| {
        s.object(s.find_on_battlefield(p, c).unwrap())
            .unwrap()
            .tapped
    };
    assert!(!tapped(P0, &FOREST));
    assert!(!tapped(P0, &SNOW_COVERED_FOREST));
    assert!(tapped(P0, &THORNWOOD_FALLS));
    assert!(tapped(P1, &FOREST));
}

#[test]
fn elder_druid_taps_or_untaps_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[ELDER_DRUID])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let druid = s.find_on_battlefield(P0, &ELDER_DRUID).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, druid, "tap or untap");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            druid,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    // Tap (0) rather than untap (1).
    let s = option(&s, P0, 0);
    assert!(s.object(cub).unwrap().tapped);
    assert!(s.object(druid).unwrap().tapped);
}

#[test]
fn elder_gargaroth_gains_life_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELDER_GARGAROTH])
        .build();
    let gargaroth = s.find_on_battlefield(P0, &ELDER_GARGAROTH).unwrap();
    let s = attack(&s, P0, &[gargaroth], P1);
    // Mode 1: gain 3 life.
    let s = option(&s, P0, 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // Vigilance.
    assert!(!s.object(gargaroth).unwrap().tapped);
}

#[test]
fn elder_gargaroth_makes_a_beast_when_it_blocks() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELDER_GARGAROTH])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let gargaroth = s.find_on_battlefield(P0, &ELDER_GARGAROTH).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[cub], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, gargaroth, cub);
    let s = option(&s, P0, 0);
    let s = resolve_top(&s);
    let beasts = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Beast Token")
        .count();
    assert_eq!(beasts, 1);
}

#[test]
fn elemental_bond_draws_for_a_big_creature_only() {
    let s = Scenario::new()
        .battlefield(P0, &[ELEMENTAL_BOND])
        .hand(P0, &[BEAR_CUB, CRAW_WURM])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast_creature(&s, &BEAR_CUB);
    assert!(s.stack.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = resolve_top(&cast_creature(&s, &CRAW_WURM));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn elven_cache_returns_a_card_from_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ELVEN_CACHE])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .graveyard(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let theirs = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ELVEN_CACHE,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELVEN_CACHE,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn elven_riders_can_be_blocked_only_by_walls_and_fliers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELVEN_RIDERS])
        .battlefield(P1, &[BEAR_CUB, WALL_OF_JUNK, SERRA_ANGEL])
        .build();
    let riders = s.find_on_battlefield(P0, &ELVEN_RIDERS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = to_blockers(&attack(&s, P0, &[riders], P1));
    let by = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: riders,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(by(cub).is_err());
    assert!(by(wall).is_ok());
    assert!(by(angel).is_ok());
}

#[test]
fn elvish_bard_must_be_blocked_by_every_able_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELVISH_BARD])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let bard = s.find_on_battlefield(P0, &ELVISH_BARD).unwrap();
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let s = to_blockers(&attack(&s, P0, &[bard], P1));
    let none = GameAction::declare_blockers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let one = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: cubs[0],
            attacker: bard,
        }],
    )
    .build();
    assert!(apply(&s, one, &ApplyFlags::NONE).is_err());
    let _ = blocks(&s, &[(cubs[0], bard), (cubs[1], bard)]);
}

#[test]
fn elvish_berserker_grows_for_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ELVISH_BERSERKER])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let berserker = s.find_on_battlefield(P0, &ELVISH_BERSERKER).unwrap();
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let s = to_blockers(&attack(&s, P0, &[berserker], P1));
    let s = blocks(&s, &[(cubs[0], berserker), (cubs[1], berserker)]);
    // One trigger, not one per blocker.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, berserker), 3);
    assert_eq!(toughness(&s, berserker), 3);
}

#[test]
fn elvish_champion_pumps_every_other_elf_and_gives_forestwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_CHAMPION, LLANOWAR_ELVES, BEAR_CUB])
        .battlefield(P1, &[ELVISH_WARRIOR])
        .build();
    let champion = s.find_on_battlefield(P0, &ELVISH_CHAMPION).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &ELVISH_WARRIOR).unwrap();
    assert_eq!(power(&s, elves), 2);
    assert!(s.has_keyword(elves, Keyword::Forestwalk));
    // Every Elf, whoever controls it.
    assert_eq!(power(&s, theirs), 3);
    assert!(s.has_keyword(theirs, Keyword::Forestwalk));
    assert_eq!(power(&s, champion), 2);
    assert!(!s.has_keyword(champion, Keyword::Forestwalk));
    assert_eq!(power(&s, cub), 2);
    assert!(!s.has_keyword(cub, Keyword::Forestwalk));
}

#[test]
fn elvish_clancaller_pumps_your_elves_and_fetches_another() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_CLANCALLER, LLANOWAR_ELVES])
        .battlefield(P1, &[ELVISH_WARRIOR])
        .library(P0, &[FOREST, ELVISH_CLANCALLER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let caller = s.find_on_battlefield(P0, &ELVISH_CLANCALLER).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &ELVISH_WARRIOR).unwrap();
    assert_eq!(power(&s, elves), 2);
    assert_eq!(power(&s, theirs), 2);
    assert_eq!(power(&s, caller), 1);
    let i = ability_index(&s, caller, "Search your library");
    let s = resolve_top(&activate(&s, P0, caller, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let found = find_in_library(&s, P0, &ELVISH_CLANCALLER).unwrap();
        choose(&s, P0, vec![found])
    } else {
        s
    };
    let callers = s
        .permanents()
        .filter(|o| o.card.name == "Elvish Clancaller")
        .count();
    assert_eq!(callers, 2);
    // Each pumps the other.
    assert_eq!(power(&s, caller), 2);
    assert_eq!(power(&s, elves), 3);
}

#[test]
fn elvish_lyrist_destroys_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_LYRIST])
        .battlefield(P1, &[ELEMENTAL_BOND])
        .mana(P0, ManaType::Green, 1)
        .build();
    let lyrist = s.find_on_battlefield(P0, &ELVISH_LYRIST).unwrap();
    let bond = s.find_on_battlefield(P1, &ELEMENTAL_BOND).unwrap();
    let i = ability_index(&s, lyrist, "Destroy target enchantment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lyrist,
            i,
            vec![Target::Object(bond)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &ELEMENTAL_BOND).is_some());
    assert!(s.find_in_graveyard(P0, &ELVISH_LYRIST).is_some());
}

#[test]
fn elvish_scrapper_destroys_an_artifact_not_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_SCRAPPER])
        .battlefield(P1, &[WALL_OF_JUNK, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let scrapper = s.find_on_battlefield(P0, &ELVISH_SCRAPPER).unwrap();
    let junk = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, scrapper, "Destroy target artifact");
    let with = |t| {
        activate(
            &s,
            P0,
            scrapper,
            i,
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(with(cub).is_err());
    let s = resolve_top(&with(junk).unwrap());
    assert!(s.find_on_battlefield(P1, &WALL_OF_JUNK).is_none());
    assert!(s.find_in_graveyard(P0, &ELVISH_SCRAPPER).is_some());
}

#[test]
fn elvish_mystic_adds_green() {
    let s = Scenario::new().battlefield(P0, &[ELVISH_MYSTIC]).build();
    let mystic = s.find_on_battlefield(P0, &ELVISH_MYSTIC).unwrap();
    let s = activate(&s, P0, mystic, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn elvish_pioneer_puts_a_basic_land_from_hand_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_PIONEER, FOREST, THORNWOOD_FALLS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast_creature(&s, &ELVISH_PIONEER));
    // The nonbasic land isn't a candidate.
    let falls = s.find_in_hand(P0, &THORNWOOD_FALLS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![falls],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.find_in_hand(P0, &THORNWOOD_FALLS).is_some());
}

#[test]
fn elvish_piper_puts_a_creature_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_PIPER])
        .hand(P0, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let piper = s.find_on_battlefield(P0, &ELVISH_PIPER).unwrap();
    let i = ability_index(&s, piper, "creature card from your hand");
    let s = resolve_top(&activate(&s, P0, piper, i, vec![], Payment::from_pool()).unwrap());
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

#[test]
fn elvish_reclaimer_grows_with_three_lands_in_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_RECLAIMER])
        .graveyard(P0, &[FOREST, FOREST])
        .graveyard(P1, &[FOREST])
        .build();
    let reclaimer = s.find_on_battlefield(P0, &ELVISH_RECLAIMER).unwrap();
    assert_eq!(power(&s, reclaimer), 1);
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_RECLAIMER])
        .graveyard(P0, &[FOREST, FOREST, ISLAND])
        .build();
    let reclaimer = s.find_on_battlefield(P0, &ELVISH_RECLAIMER).unwrap();
    assert_eq!(power(&s, reclaimer), 3);
    assert_eq!(toughness(&s, reclaimer), 4);
}

#[test]
fn elvish_reclaimer_sacrifices_a_land_to_fetch_any_land_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_RECLAIMER, FOREST])
        .library(P0, &[BEAR_CUB, THORNWOOD_FALLS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let reclaimer = s.find_on_battlefield(P0, &ELVISH_RECLAIMER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, reclaimer, "Search your library for a land card");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(forest)];
    let s = resolve_top(&activate(&s, P0, reclaimer, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = if s.pending.is_some() {
        let falls = find_in_library(&s, P0, &THORNWOOD_FALLS).unwrap();
        choose(&s, P0, vec![falls])
    } else {
        s
    };
    let falls = s.find_on_battlefield(P0, &THORNWOOD_FALLS).unwrap();
    assert!(s.object(falls).unwrap().tapped);
}

#[test]
fn elvish_rejuvenator_puts_a_land_from_the_top_five_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_REJUVENATOR])
        .library(P0, &[BEAR_CUB, CRAW_WURM, FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_creature(&s, &ELVISH_REJUVENATOR));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    // The other four go to the bottom: the Mountain (sixth) is now on top.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Mountain");
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn elvish_visionary_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[ELVISH_VISIONARY])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_creature(&s, &ELVISH_VISIONARY));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Emerald Oryx – Fungal Rebirth -----

#[test]
fn core_green_vanilla_oryx_and_baloth() {
    let s = Scenario::new()
        .battlefield(P0, &[EMERALD_ORYX, ENORMOUS_BALOTH])
        .build();
    let oryx = s.find_on_battlefield(P0, &EMERALD_ORYX).unwrap();
    let baloth = s.find_on_battlefield(P0, &ENORMOUS_BALOTH).unwrap();
    assert!(s.has_keyword(oryx, Keyword::Forestwalk));
    assert_eq!((power(&s, oryx), toughness(&s, oryx)), (2, 3));
    assert_eq!((power(&s, baloth), toughness(&s, baloth)), (7, 7));
}

#[test]
fn enlarge_pumps_grants_trample_and_must_be_blocked() {
    let s = Scenario::new()
        .hand(P0, &[ENLARGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENLARGE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (9, 9));
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let none = GameAction::declare_blockers(P1, vec![]).build();
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let _ = block(&s, P1, lions, cub);
}

#[test]
fn entangling_vines_keeps_a_tapped_creature_tapped() {
    let s = Scenario::new()
        .hand(P0, &[ENTANGLING_VINES])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    // "Enchant tapped creature": an untapped one can't be enchanted.
    assert!(
        try_cast(
            &s,
            P0,
            &ENTANGLING_VINES,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTANGLING_VINES,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(cub).unwrap().tapped);
}

/// A stand-in for Vivien, Nature's Avenger (not in the store): a card with
/// that name is all Ethereal Elk looks for.
fn test_vivien() -> CardDefinition {
    CardDefinition::planeswalker(
        OracleId::new("test-vivien-natures-avenger"),
        "Vivien, Nature's Avenger",
        "{3}{G}{G}",
        "Vivien",
        3,
    )
}

#[test]
fn ethereal_elk_finds_vivien_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[ETHEREAL_ELK])
        .card_in_graveyard(P0, test_vivien())
        .graveyard(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mut s = resolve_top(&cast_creature(&s, &ETHEREAL_ELK));
    let elk = s.find_on_battlefield(P0, &ETHEREAL_ELK).unwrap();
    assert!(s.has_keyword(elk, Keyword::Trample));
    // "You may", then the graveyard alone, then Vivien.
    let mut steps = 0;
    while let Some(d) = s.pending.clone() {
        steps += 1;
        assert!(steps < 5, "too many choices: {d:?}");
        s = match d {
            Decision::EffectChoice {
                choice: EffectChoice::Optional { .. },
                ..
            } => option(&s, P0, 1),
            Decision::EffectChoice {
                choice: EffectChoice::ChoiceOf { .. },
                ..
            } => option(&s, P0, 1),
            Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            } => {
                // Only the card named Vivien qualifies.
                assert_eq!(candidates.len(), 1);
                choose(&s, P0, candidates)
            }
            other => panic!("unexpected {other:?}"),
        };
    }
    assert!(
        s.player(P0)
            .hand
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Vivien, Nature's Avenger")
    );
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn evolutionary_leap_sacrifices_a_creature_to_reveal_until_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[EVOLUTIONARY_LEAP, SAVANNAH_LIONS])
        .library(P0, &[FOREST, ISLAND, BEAR_CUB, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let leap = s.find_on_battlefield(P0, &EVOLUTIONARY_LEAP).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, leap, "Reveal cards");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(lions)];
    let s = resolve_top(&activate(&s, P0, leap, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // The Swamp is on top; the Forest and Island went to the bottom.
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Swamp");
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn fallow_earth_puts_a_land_on_top_of_its_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[FALLOW_EARTH])
        .battlefield(P1, &[MOUNTAIN, SAVANNAH_LIONS])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FALLOW_EARTH,
            vec![Target::Object(lions)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FALLOW_EARTH,
        vec![Target::Object(mountain)],
        Payment::from_pool(),
    ));
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Mountain");
}

#[test]
fn familiar_ground_stops_double_blocks_of_your_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FAMILIAR_GROUND, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[lions], P1));
    let double = GameAction::declare_blockers(
        P1,
        cubs.iter()
            .map(|c| BlockDeclaration {
                blocker: *c,
                attacker: lions,
            })
            .collect(),
    )
    .build();
    assert!(apply(&s, double, &ApplyFlags::NONE).is_err());
    let _ = block(&s, P1, cubs[0], lions);
}

#[test]
fn farseek_puts_a_nonforest_basic_type_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[FARSEEK])
        .library(P0, &[FOREST, MOUNTAIN, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &FARSEEK, vec![], Payment::from_pool()));
    // Only the Mountain is a Plains, Island, Swamp, or Mountain card.
    assert_eq!(card_candidates(&s).len(), 1);
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    assert!(s.object(mountain).unwrap().tapped);
}

#[test]
fn fauna_shaman_discards_a_creature_card_to_tutor_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FAUNA_SHAMAN])
        .hand(P0, &[BEAR_CUB, FOREST])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let shaman = s.find_on_battlefield(P0, &FAUNA_SHAMAN).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let land = s.find_in_hand(P0, &FOREST).unwrap();
    let i = ability_index(&s, shaman, "Search your library for a creature card");
    // A land isn't a creature card to discard.
    let mut bad = Payment::from_pool();
    bad.additional = vec![AdditionalCost::Discard(land)];
    assert!(activate(&s, P0, shaman, i, vec![], bad).is_err());
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Discard(cub)];
    let s = resolve_top(&activate(&s, P0, shaman, i, vec![], payment).unwrap());
    assert!(s.object(shaman).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(card_candidates(&s).len(), 1);
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn fecundity_lets_the_dead_creatures_controller_draw() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FECUNDITY])
        .battlefield(P1, &[BEAR_CUB])
        .library(P1, &[FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // The Bear Cub's controller, not Fecundity's, decides.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let declined = option(&s, P1, 0);
    assert!(declined.find_in_hand(P1, &FOREST).is_none());
    let s = option(&s, P1, 1);
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn feline_sovereign_pumps_cats_protects_them_from_dogs_and_destroys_an_artifact() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FELINE_SOVEREIGN, SAVANNAH_LIONS])
        .battlefield(P1, &[ALPINE_WATCHDOG, ALADDINS_RING])
        .build();
    let sovereign = s.find_on_battlefield(P0, &FELINE_SOVEREIGN).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let dog = s.find_on_battlefield(P1, &ALPINE_WATCHDOG).unwrap();
    let ring = s.find_on_battlefield(P1, &ALADDINS_RING).unwrap();
    // "Other Cats": the Lions, not the Sovereign itself.
    assert_eq!((power(&s, lions), toughness(&s, lions)), (3, 2));
    assert_eq!((power(&s, sovereign), toughness(&s, sovereign)), (2, 3));
    let s = to_blockers(&attack(&s, P0, &[lions, sovereign], P1));
    // Protection from Dogs: the Watchdog can't block the Lions...
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: dog,
                    attacker: lions
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // ...but can block the Sovereign.
    let s = block(&s, P1, dog, sovereign);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(ring)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ALADDINS_RING).is_some());
    assert_eq!(s.player(P1).life, 17);
}

#[test]
fn femeref_archers_shoots_an_attacking_flier() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FEMEREF_ARCHERS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .build();
    let archers = s.find_on_battlefield(P0, &FEMEREF_ARCHERS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = attack(&s, P1, &[angel, cub], P0);
    let s = advance_until(&s, |s| s.priority == Some(P0));
    let i = ability_index(&s, archers, "4 damage");
    // The Bear Cub is attacking but has no flying.
    assert!(
        activate(
            &s,
            P0,
            archers,
            i,
            vec![Target::Object(cub)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            archers,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn feral_incarnation_convokes_three_beasts() {
    let s = Scenario::new()
        .hand(P0, &[FERAL_INCARNATION])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub, lions])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &FERAL_INCARNATION, vec![], payment));
    assert!(s.object(cub).unwrap().tapped);
    let beasts: Vec<_> = s
        .permanents()
        .filter(|o| o.card.name == "Beast Token" && o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(beasts.len(), 3);
    assert_eq!((power(&s, beasts[0]), toughness(&s, beasts[0])), (3, 3));
}

#[test]
fn feral_invocation_flashes_in_for_plus_two() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[FERAL_INVOCATION])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    // Cast during combat (flash).
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_INVOCATION,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
}

#[test]
fn ferocious_pup_makes_a_wolf() {
    let s = Scenario::new()
        .hand(P0, &[FEROCIOUS_PUP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_creature(&s, &FEROCIOUS_PUP));
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    assert_eq!((power(&s, wolf), toughness(&s, wolf)), (2, 2));
}

#[test]
fn flinthoof_boar_grows_with_a_mountain_and_buys_haste() {
    let without = Scenario::new().battlefield(P0, &[FLINTHOOF_BOAR]).build();
    let boar = without.find_on_battlefield(P0, &FLINTHOOF_BOAR).unwrap();
    assert_eq!(power(&without, boar), 2);
    let s = Scenario::new()
        .battlefield(P0, &[FLINTHOOF_BOAR, MOUNTAIN])
        .mana(P0, ManaType::Red, 1)
        .build();
    let boar = s.find_on_battlefield(P0, &FLINTHOOF_BOAR).unwrap();
    assert_eq!((power(&s, boar), toughness(&s, boar)), (3, 3));
    let i = ability_index(&s, boar, "gains haste");
    let s = resolve_top(&activate(&s, P0, boar, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(boar, Keyword::Haste));
}

#[test]
fn fog_prevents_combat_damage_but_not_other_damage() {
    let s = Scenario::new()
        .hand(P0, &[FOG, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &FOG, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 17);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = block(&s, P1, lions, cub);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.object(cub).unwrap().damage, 0);
    assert_eq!(s.object(lions).unwrap().damage, 0);
}

#[test]
fn foratog_sacrifices_a_forest_to_grow() {
    let s = Scenario::new()
        .battlefield(P0, &[FORATOG, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let atog = s.find_on_battlefield(P0, &FORATOG).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, atog, "Sacrifice a Forest");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(forest)];
    let s = resolve_top(&activate(&s, P0, atog, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!((power(&s, atog), toughness(&s, atog)), (3, 4));
}

#[test]
fn force_of_nature_deals_eight_unless_you_pay_gggg() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FORCE_OF_NATURE, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let nature = s.find_on_battlefield(P0, &FORCE_OF_NATURE).unwrap();
    assert!(s.has_keyword(nature, Keyword::Trample));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&forests)));
    assert_eq!(paid.player(P0).life, 20);
    let declined = pay(&s, P0, None);
    assert_eq!(declined.player(P0).life, 12);
}

#[test]
fn frilled_sandwalla_pumps_only_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[FRILLED_SANDWALLA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let lizard = s.find_on_battlefield(P0, &FRILLED_SANDWALLA).unwrap();
    let i = ability_index(&s, lizard, "+2/+2");
    let s = resolve_top(&activate(&s, P0, lizard, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, lizard), toughness(&s, lizard)), (3, 3));
    assert!(activate(&s, P0, lizard, i, vec![], Payment::from_pool()).is_err());
}

fn fungal_rebirth(creature_died: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[FUNGAL_REBIRTH])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .graveyard(P1, &[SAVANNAH_LIONS])
        .creature_died_this_turn(creature_died)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let lions = s.find_in_graveyard(P1, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    // A permanent card from your own graveyard only.
    for bad in [bolt, lions] {
        assert!(
            try_cast(
                &s,
                P0,
                &FUNGAL_REBIRTH,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_REBIRTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    s
}

#[test]
fn fungal_rebirth_makes_saprolings_if_a_creature_died() {
    let saprolings = |s: &GameState| {
        s.permanents()
            .filter(|o| o.card.name == "Saproling Token")
            .count()
    };
    assert_eq!(saprolings(&fungal_rebirth(true)), 2);
    assert_eq!(saprolings(&fungal_rebirth(false)), 0);
}

// ----- Fungal Sprouting – Ghirapur Guide -----

fn named_count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

#[test]
fn fungal_sprouting_makes_saprolings_equal_to_the_greatest_power() {
    let s = Scenario::new()
        .hand(P0, &[FUNGAL_SPROUTING])
        .battlefield(P0, &[CRAW_WURM, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FUNGAL_SPROUTING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&s, P0, "Saproling Token"), 6);
}

#[test]
fn fungusaur_grows_when_dealt_damage() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[FUNGUSAUR])
        .counters(P0, &FUNGUSAUR, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let fungusaur = s.find_on_battlefield(P0, &FUNGUSAUR).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(fungusaur)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, fungusaur), 3);
}

#[test]
fn fyndhorn_brownie_untaps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[FYNDHORN_BROWNIE])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let brownie = s.find_on_battlefield(P0, &FYNDHORN_BROWNIE).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let index = ability_index(&s, brownie, "Untap target creature");
    let s = activate(
        &s,
        P0,
        brownie,
        index,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(cub).unwrap().tapped);
    assert!(s.object(brownie).unwrap().tapped);
}

#[test]
fn fyndhorn_elder_adds_two_green() {
    let s = Scenario::new().battlefield(P0, &[FYNDHORN_ELDER]).build();
    let elder = s.find_on_battlefield(P0, &FYNDHORN_ELDER).unwrap();
    let s = activate(&s, P0, elder, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
}

#[test]
fn gaeas_herald_stops_counters_on_creature_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GAEAS_HERALD])
        .hand(P0, &[BEAR_CUB, GIANT_GROWTH])
        .hand(P1, &[CANCEL, CANCEL])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Blue, 6)
        .build();
    let herald = s.find_on_battlefield(P0, &GAEAS_HERALD).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let cub = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // A noncreature spell is countered as usual.
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(herald)],
        Payment::from_pool(),
    );
    let growth = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(growth)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &GIANT_GROWTH).is_some());
    assert_eq!(power(&s, herald), 1);
}

/// Gaea's Herald: its ability works only on the battlefield (rule 113.6), so
/// the Herald itself can be countered.
#[test]
fn gaeas_herald_itself_can_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[GAEAS_HERALD])
        .hand(P1, &[CANCEL])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GAEAS_HERALD, vec![], Payment::from_pool());
    let herald = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(herald)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GAEAS_HERALD).is_some());
}

#[test]
fn gaeas_liege_counts_your_forests_or_the_defenders() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GAEAS_LIEGE, FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let liege = s.find_on_battlefield(P0, &GAEAS_LIEGE).unwrap();
    assert_eq!(power(&s, liege), 2);
    assert_eq!(toughness(&s, liege), 2);
    let s = attack(&s, P0, &[liege], P1);
    assert_eq!(power(&s, liege), 4);
    assert_eq!(toughness(&s, liege), 4);
}

#[test]
fn gaeas_liege_turns_a_land_into_a_forest_while_it_remains() {
    let s = Scenario::new()
        .battlefield(P0, &[GAEAS_LIEGE, FOREST, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let liege = s.find_on_battlefield(P0, &GAEAS_LIEGE).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let index = ability_index(&s, liege, "becomes a Forest");
    let s = activate(
        &s,
        P0,
        liege,
        index,
        vec![Target::Object(mountain)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let c = s.characteristics(mountain).unwrap();
    assert!(c.has_subtype("Forest") && !c.has_subtype("Mountain"));
    assert_eq!(power(&s, liege), 2);
    // Once the Liege is gone, the land is a Mountain again.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(liege)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GAEAS_LIEGE).is_some());
    let c = s.characteristics(mountain).unwrap();
    assert!(c.has_subtype("Mountain") && !c.has_subtype("Forest"));
}

#[test]
fn gang_of_elk_grows_two_for_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GANG_OF_ELK])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let elk = s.find_on_battlefield(P0, &GANG_OF_ELK).unwrap();
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let s = to_blockers(&attack(&s, P0, &[elk], P1));
    let s = blocks(&s, &[(cubs[0], elk), (cubs[1], elk)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, elk), 9);
    assert_eq!(toughness(&s, elk), 8);
}

#[test]
fn gargos_fights_when_your_creature_is_targeted_by_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[GARGOS_VICIOUS_WATCHER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let gargos = s.find_on_battlefield(P0, &GARGOS_VICIOUS_WATCHER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    // It can't fight a creature you control.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(lions)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(gargos).unwrap().damage, 2);
}

#[test]
fn gargos_makes_hydra_spells_cost_four_less() {
    let s = Scenario::new()
        .hand(P0, &[HEROES_BANE])
        .battlefield(P0, &[GARGOS_VICIOUS_WATCHER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &HEROES_BANE, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &HEROES_BANE).is_some());
}

/// Activates the loyalty ability of P0's `walker` whose text starts with `cost`.
fn walker_ability(s: &GameState, walker: &OracleId, cost: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    let i = ability_index(s, id, cost);
    activate(s, P0, id, i, targets, Payment::from_pool()).unwrap()
}

fn loyalty_of(s: &GameState, walker: &OracleId) -> u32 {
    let id = s.find_on_battlefield(P0, walker).unwrap();
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

#[test]
fn garruk_wildspeaker_untaps_two_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_WILDSPEAKER])
        .battlefield_tapped(P0, &[FOREST, MOUNTAIN])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&walker_ability(
        &s,
        &GARRUK_WILDSPEAKER,
        "+1:",
        vec![Target::Object(forest), Target::Object(mountain)],
    ));
    assert!(!s.object(forest).unwrap().tapped);
    assert!(!s.object(mountain).unwrap().tapped);
    assert_eq!(loyalty_of(&s, &GARRUK_WILDSPEAKER), 4);
}

#[test]
fn garruk_wildspeaker_makes_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_WILDSPEAKER])
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_WILDSPEAKER, "−1:", vec![]));
    assert_eq!(named_count(&s, P0, "Beast Token"), 1);
    assert_eq!(loyalty_of(&s, &GARRUK_WILDSPEAKER), 2);
}

#[test]
fn garruk_wildspeaker_overruns() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_WILDSPEAKER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P0, &GARRUK_WILDSPEAKER, CounterKind::Loyalty, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&walker_ability(&s, &GARRUK_WILDSPEAKER, "−4:", vec![]));
    assert_eq!(power(&s, cub), 5);
    assert_eq!(toughness(&s, cub), 5);
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(power(&s, lions), 2);
    assert!(s.find_in_graveyard(P0, &GARRUK_WILDSPEAKER).is_some());
}

#[test]
fn core_green_garruks_beasts() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUKS_COMPANION, GARRUKS_GOREHORN])
        .build();
    let companion = s.find_on_battlefield(P0, &GARRUKS_COMPANION).unwrap();
    let gorehorn = s.find_on_battlefield(P0, &GARRUKS_GOREHORN).unwrap();
    assert!(s.has_keyword(companion, Keyword::Trample));
    assert_eq!(power(&s, gorehorn), 7);
    assert_eq!(toughness(&s, gorehorn), 3);
}

#[test]
fn garruks_harbinger_looks_at_that_many_cards_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUKS_HARBINGER])
        .library(
            P0,
            &[FOREST, SAVANNAH_LIONS, GIANT_GROWTH, FOREST, BEAR_CUB],
        )
        .build();
    let harbinger = s.find_on_battlefield(P0, &GARRUKS_HARBINGER).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = hit_unblocked(&s, harbinger);
    assert_eq!(s.player(P1).life, 16);
    let s = resolve_top(&s);
    // Only the creature among the top four may be taken.
    assert_eq!(card_candidates(&s), vec![lions]);
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(library[0], cub);
}

#[test]
fn garruks_harbinger_has_hexproof_from_black() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUKS_HARBINGER])
        .hand(P1, &[DARK_BANISHING])
        .mana(P1, ManaType::Black, 3)
        .build();
    let harbinger = s.find_on_battlefield(P0, &GARRUKS_HARBINGER).unwrap();
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &DARK_BANISHING,
            vec![Target::Object(harbinger)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn garruks_horde_casts_creatures_from_the_top_of_the_library() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUKS_HORDE])
        .library(P0, &[BEAR_CUB, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let horde = s.find_on_battlefield(P0, &GARRUKS_HORDE).unwrap();
    assert!(s.has_keyword(horde, Keyword::Trample));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_from(&s, P0, cub, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // A noncreature card on top can't be cast from there.
    let growth = find_in_library(&s, P0, &GIANT_GROWTH).unwrap();
    let horde = s.find_on_battlefield(P0, &GARRUKS_HORDE).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(horde)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn garruks_packleader_draws_for_another_big_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUKS_PACKLEADER])
        .hand(P0, &[BEAR_CUB, CRAW_WURM])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 8)
        .build();
    let s = cast_creature(&s, &BEAR_CUB);
    assert!(s.stack.is_empty());
    let s = cast_creature(&s, &CRAW_WURM);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let hand = s.player(P0).hand.len();
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

#[test]
fn garruks_warsteed_finds_garruk_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GARRUKS_WARSTEED])
        .graveyard(P0, &[GARRUK_SAVAGE_HERALD])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 5)
        .build();
    let garruk = s.find_in_graveyard(P0, &GARRUK_SAVAGE_HERALD).unwrap();
    let s = cast_creature(&s, &GARRUKS_WARSTEED);
    let warsteed = s.find_on_battlefield(P0, &GARRUKS_WARSTEED).unwrap();
    assert!(s.has_keyword(warsteed, Keyword::Vigilance));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    // The graveyard only.
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![garruk]);
    assert!(s.find_in_hand(P0, &GARRUK_SAVAGE_HERALD).is_some());
}

#[test]
fn garruk_savage_herald_takes_a_creature_off_the_top() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_SAVAGE_HERALD])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_SAVAGE_HERALD, "+1:", vec![]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(loyalty_of(&s, &GARRUK_SAVAGE_HERALD), 6);
}

#[test]
fn garruk_savage_herald_puts_a_noncreature_on_the_bottom() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_SAVAGE_HERALD])
        .library(P0, &[FOREST, BEAR_CUB])
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&walker_ability(&s, &GARRUK_SAVAGE_HERALD, "+1:", vec![]));
    assert!(s.player(P0).hand.is_empty());
    let library = &s.player(P0).library;
    assert_eq!(library.last(), Some(&forest));
    assert_eq!(library.len(), 2);
}

#[test]
fn garruk_savage_herald_has_a_creature_deal_its_power_to_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_SAVAGE_HERALD, CRAW_WURM])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let garruk = s.find_on_battlefield(P0, &GARRUK_SAVAGE_HERALD).unwrap();
    let i = ability_index(&s, garruk, "−2:");
    // "Another" target creature.
    assert!(
        activate(
            &s,
            P0,
            garruk,
            i,
            vec![Target::Object(wurm), Target::Object(wurm)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(&walker_ability(
        &s,
        &GARRUK_SAVAGE_HERALD,
        "−2:",
        vec![Target::Object(wurm), Target::Object(angel)],
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // Only one-sided: the Wurm isn't dealt damage.
    assert_eq!(s.object(wurm).unwrap().damage, 0);
}

#[test]
fn garruk_savage_herald_lets_creatures_assign_damage_as_though_unblocked() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_SAVAGE_HERALD, CRAW_WURM])
        .permanent(P1, sturdy())
        .counters(P0, &GARRUK_SAVAGE_HERALD, CounterKind::Loyalty, 2)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let wall = s.find_on_battlefield_named(P1, "Sturdy").unwrap();
    let s = resolve_top(&walker_ability(&s, &GARRUK_SAVAGE_HERALD, "−7:", vec![]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[wurm], P1));
    let s = blocks(&s, &[(wall, wurm)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        amount,
        as_though_unblocked: Some(to),
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected the as-though-unblocked choice, got {:?}",
            s.pending
        );
    };
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment { target: to, amount }],
        },
    );
    assert_eq!(s.player(P1).life, 14);
    assert_eq!(s.object(wall).unwrap().damage, 0);
}

#[test]
fn garruk_caller_of_beasts_takes_every_creature_from_the_top_five() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CALLER_OF_BEASTS])
        .library(
            P0,
            &[BEAR_CUB, FOREST, SAVANNAH_LIONS, SWAMP, ISLAND, MOUNTAIN],
        )
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_CALLER_OF_BEASTS, "+1:", vec![]));
    // Rule 401.4: the rest go to the bottom in the order chosen.
    let rest: Vec<ObjectId> = [FOREST, SWAMP, ISLAND]
        .iter()
        .map(|c| find_in_library(&s, P0, c).unwrap())
        .collect();
    let s = choose(&s, P0, rest.clone());
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(s.object(library[0]).unwrap().card.name, "Mountain");
    assert_eq!(library[1..].to_vec(), rest);
    assert_eq!(loyalty_of(&s, &GARRUK_CALLER_OF_BEASTS), 5);
}

#[test]
fn garruk_caller_of_beasts_puts_a_green_creature_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CALLER_OF_BEASTS])
        .hand(P0, &[CRAW_WURM, SAVANNAH_LIONS])
        .build();
    let wurm = s.find_in_hand(P0, &CRAW_WURM).unwrap();
    let s = resolve_top(&walker_ability(&s, &GARRUK_CALLER_OF_BEASTS, "−3:", vec![]));
    // Savannah Lions is white.
    assert_eq!(card_candidates(&s), vec![wurm]);
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    assert_eq!(loyalty_of(&s, &GARRUK_CALLER_OF_BEASTS), 1);
}

#[test]
fn garruk_caller_of_beasts_emblem_fetches_a_creature_for_each_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_CALLER_OF_BEASTS])
        .counters(P0, &GARRUK_CALLER_OF_BEASTS, CounterKind::Loyalty, 3)
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST, CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_CALLER_OF_BEASTS, "−7:", vec![]));
    assert_eq!(s.command.len(), 1);
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    assert_eq!(card_candidates(&s), vec![wurm]);
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn garruk_primal_hunter_makes_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_PRIMAL_HUNTER])
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_PRIMAL_HUNTER, "+1:", vec![]));
    assert_eq!(named_count(&s, P0, "Beast Token"), 1);
    assert_eq!(loyalty_of(&s, &GARRUK_PRIMAL_HUNTER), 4);
}

#[test]
fn garruk_primal_hunter_draws_the_greatest_power() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_PRIMAL_HUNTER, CRAW_WURM, BEAR_CUB])
        .unknown_library(P0, 10)
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_PRIMAL_HUNTER, "−3:", vec![]));
    assert_eq!(s.player(P0).hand.len(), 6);
}

#[test]
fn garruk_primal_hunter_makes_a_wurm_per_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_PRIMAL_HUNTER, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .counters(P0, &GARRUK_PRIMAL_HUNTER, CounterKind::Loyalty, 3)
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_PRIMAL_HUNTER, "−6:", vec![]));
    assert_eq!(named_count(&s, P0, "Wurm Token"), 3);
}

#[test]
fn garruk_unleashed_pumps_up_to_one_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_UNLEASHED, BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let with_target = resolve_top(&walker_ability(
        &s,
        &GARRUK_UNLEASHED,
        "+1:",
        vec![Target::Object(cub)],
    ));
    assert_eq!(power(&with_target, cub), 5);
    assert_eq!(toughness(&with_target, cub), 5);
    assert!(with_target.has_keyword(cub, Keyword::Trample));
    let without = resolve_top(&walker_ability(&s, &GARRUK_UNLEASHED, "+1:", vec![]));
    assert_eq!(power(&without, cub), 2);
    assert_eq!(loyalty_of(&without, &GARRUK_UNLEASHED), 5);
}

#[test]
fn garruk_unleashed_makes_a_beast_and_gains_loyalty_when_outnumbered() {
    let beast = |opposing: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[GARRUK_UNLEASHED])
            .battlefield(P1, opposing)
            .build();
        let s = resolve_top(&walker_ability(&s, &GARRUK_UNLEASHED, "−2:", vec![]));
        assert_eq!(named_count(&s, P0, "Beast Token"), 1);
        loyalty_of(&s, &GARRUK_UNLEASHED)
    };
    // The Beast is counted: two opposing creatures outnumber one.
    assert_eq!(beast(&[BEAR_CUB, SAVANNAH_LIONS]), 3);
    assert_eq!(beast(&[BEAR_CUB]), 2);
}

#[test]
fn garruk_unleashed_emblem_fetches_a_creature_at_your_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[GARRUK_UNLEASHED])
        .counters(P0, &GARRUK_UNLEASHED, CounterKind::Loyalty, 3)
        .library(P0, &[FOREST, CRAW_WURM])
        .build();
    let s = resolve_top(&walker_ability(&s, &GARRUK_UNLEASHED, "−7:", vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
}

#[test]
fn gather_courage_pumps_and_convokes() {
    let s = Scenario::new()
        .hand(P0, &[GATHER_COURAGE])
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Convoke(vec![cub])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P0,
        &GATHER_COURAGE,
        vec![Target::Object(cub)],
        payment,
    ));
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!(power(&s, cub), 4);
    assert_eq!(toughness(&s, cub), 4);
}

fn gather_the_pack(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[GATHER_THE_PACK])
        .graveyard(P0, graveyard)
        .library(
            P0,
            &[BEAR_CUB, FOREST, SAVANNAH_LIONS, SWAMP, ISLAND, CRAW_WURM],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    resolve_top(&cast(
        &s,
        P0,
        &GATHER_THE_PACK,
        vec![],
        Payment::from_pool(),
    ))
}

#[test]
fn gather_the_pack_takes_one_creature_and_mills_the_rest() {
    let s = gather_the_pack(&[]);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(card_candidates(&s).len(), 2);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![cub, lions],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
    // Four revealed cards and the sorcery itself.
    assert_eq!(s.player(P0).graveyard.len(), 5);
}

#[test]
fn gather_the_pack_with_spell_mastery_takes_two_creatures() {
    let s = gather_the_pack(&[LIGHTNING_BOLT, SHOCK]);
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let lions = find_in_library(&s, P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![cub, lions]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn genesis_hydra_puts_a_permanent_from_the_top_x_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[GENESIS_HYDRA])
        .library(P0, &[FOREST, CRAW_WURM, BEAR_CUB, ISLAND, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = cast_x(&s, P0, &GENESIS_HYDRA, vec![], 3, Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    // Not the land, not the Wurm (mana value 6), not the fifth card.
    assert_eq!(card_candidates(&s), vec![cub]);
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
    let s = resolve_top(&s);
    let hydra = s.find_on_battlefield(P0, &GENESIS_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
}

fn ghazban_ogre_upkeep(opponent_life: i32) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[GHAZBAN_OGRE])
        .life(P1, opponent_life)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    })
}

#[test]
fn ghazban_ogre_goes_to_the_player_with_the_most_life() {
    let s = ghazban_ogre_upkeep(25);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let ogre = s.find_on_battlefield(P1, &GHAZBAN_OGRE).unwrap();
    assert_eq!(s.object(ogre).unwrap().controller, P1);
}

#[test]
fn ghazban_ogre_stays_when_life_totals_are_equal() {
    let s = ghazban_ogre_upkeep(20);
    assert!(s.stack.is_empty());
    assert!(s.find_on_battlefield(P0, &GHAZBAN_OGRE).is_some());
}

#[test]
fn ghirapur_guide_makes_a_creature_unblockable_by_small_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GHIRAPUR_GUIDE])
        .battlefield(P1, &[SAVANNAH_LIONS, CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let guide = s.find_on_battlefield(P0, &GHIRAPUR_GUIDE).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let index = ability_index(&s, guide, "can't be blocked");
    let s = activate(
        &s,
        P0,
        guide,
        index,
        vec![Target::Object(guide)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = to_blockers(&attack(&s, P0, &[guide], P1));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: lions,
                    attacker: guide,
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // A bigger creature still may block it.
    blocks(&s, &[(wurm, guide)]);
}

#[test]
fn giant_badger_gets_bigger_when_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[GIANT_BADGER])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let badger = s.find_on_battlefield(P1, &GIANT_BADGER).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let s = blocks(&s, &[(badger, cub)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, badger), 4);
    assert_eq!(toughness(&s, badger), 4);
}

/// The keyword creatures: each has its keyword and printed P/T.
#[test]
fn keyword_creatures_have_their_keywords() {
    for (card, keyword) in [
        (GIANT_SPIDER, Keyword::Reach),
        (GLADECOVER_SCOUT, Keyword::Hexproof),
        (GREATER_BASILISK, Keyword::Deathtouch),
        (GREENWOOD_SENTINEL, Keyword::Vigilance),
        (HITCHCLAW_RECLUSE, Keyword::Reach),
    ] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.has_keyword(id, keyword), "{card} lacks {keyword:?}");
    }
}

#[test]
fn grizzly_bears_is_a_vanilla_two_two() {
    let s = Scenario::new().battlefield(P0, &[GRIZZLY_BEARS]).build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(power(&s, bears), 2);
    assert_eq!(toughness(&s, bears), 2);
}

#[test]
fn gladecover_scout_cant_be_targeted_by_an_opponent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GLADECOVER_SCOUT])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let scout = s.find_on_battlefield(P0, &GLADECOVER_SCOUT).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(scout)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn greater_basilisk_destroys_what_it_damages() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GREATER_BASILISK])
        .battlefield(P1, &[CRAW_WURM])
        .build();
    let basilisk = s.find_on_battlefield(P0, &GREATER_BASILISK).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = to_blockers(&attack(&s, P0, &[basilisk], P1));
    let s = blocks(&s, &[(wurm, basilisk)]);
    let s = through_end_of_combat(&s);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
}

#[test]
fn gift_of_paradise_gains_life_and_makes_its_land_tap_for_two_of_one_color() {
    let s = Scenario::new()
        .hand(P0, &[GIFT_OF_PARADISE])
        .battlefield(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIFT_OF_PARADISE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
    // Ability 0 is the Forest's own, 1 the granted one.
    let s = activate_for_mana(&s, P0, forest, 1, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
}

#[test]
fn gnarled_sage_grows_and_gains_vigilance_after_two_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GNARLED_SAGE])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let sage = s.find_on_battlefield(P0, &GNARLED_SAGE).unwrap();
    assert!(s.has_keyword(sage, Keyword::Reach));
    assert_eq!(toughness(&s, sage), 4);
    assert!(!s.has_keyword(sage, Keyword::Vigilance));
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(power(&s, sage), 4);
    assert_eq!(toughness(&s, sage), 6);
    assert!(s.has_keyword(sage, Keyword::Vigilance));
}

#[test]
fn goreclaw_makes_big_creature_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[GORECLAW_TERROR_OF_QAL_SISMA])
        .hand(P0, &[CRAW_WURM, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CRAW_WURM, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    // The Bear Cub (power 2) still costs {1}{G}.
    let s = Scenario::new()
        .battlefield(P0, &[GORECLAW_TERROR_OF_QAL_SISMA])
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err());
}

#[test]
fn goreclaw_pumps_and_tramples_creatures_with_power_four_or_greater() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GORECLAW_TERROR_OF_QAL_SISMA, CRAW_WURM, BEAR_CUB])
        .build();
    let goreclaw = s
        .find_on_battlefield(P0, &GORECLAW_TERROR_OF_QAL_SISMA)
        .unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[goreclaw], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, goreclaw), 5);
    assert_eq!(toughness(&s, goreclaw), 4);
    assert!(s.has_keyword(goreclaw, Keyword::Trample));
    assert_eq!(power(&s, wurm), 7);
    assert!(s.has_keyword(wurm, Keyword::Trample));
    assert_eq!(power(&s, cub), 2);
    assert!(!s.has_keyword(cub, Keyword::Trample));
}

/// Activates the creature's regeneration shield, then Bolts it.
fn regenerates_from_a_bolt(card: OracleId, generic: u32) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, generic)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = s.find_on_battlefield(P0, &card).unwrap();
    let i = ability_index(&s, id, "Regenerate");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(id)],
        Payment::from_pool(),
    ));
    let o = s.object(id).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(o.damage, 0);
}

#[test]
fn gorilla_chieftain_regenerates() {
    regenerates_from_a_bolt(GORILLA_CHIEFTAIN, 1);
}

#[test]
fn horned_troll_regenerates() {
    regenerates_from_a_bolt(HORNED_TROLL, 0);
}

#[test]
fn great_sable_stag_cant_be_countered() {
    // A colourless counterspell: the Stag's protection from blue is beside
    // the point here.
    let negate = CardDefinition::instant(OracleId::new("test-counter"), "Test Counter", "{0}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .hand(P0, &[GREAT_SABLE_STAG])
        .card_in_hand(P0, negate)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &GREAT_SABLE_STAG, vec![], Payment::from_pool());
    let stag = s.stack[0].source_object();
    let negate = s.find_in_hand_named(P0, "Test Counter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            negate,
            vec![Target::Object(stag)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GREAT_SABLE_STAG).is_some());
}

#[test]
fn great_sable_stag_has_protection_from_blue_and_black() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_SABLE_STAG])
        .hand(P0, &[UNSUMMON, DOOM_BLADE, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let stag = s.find_on_battlefield(P0, &GREAT_SABLE_STAG).unwrap();
    for card in [UNSUMMON, DOOM_BLADE] {
        assert!(
            try_cast(
                &s,
                P0,
                &card,
                vec![Target::Object(stag)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    // A red spell may target it.
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(stag)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn greater_good_draws_the_sacrificed_creatures_power_then_discards_three() {
    let s = Scenario::new()
        .battlefield(P0, &[GREATER_GOOD, CRAW_WURM])
        .unknown_library(P0, 10)
        .build();
    let good = s.find_on_battlefield(P0, &GREATER_GOOD).unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(wurm)],
        ..Payment::default()
    };
    let i = ability_index(&s, good, "Sacrifice a creature");
    let s = resolve_top(&activate(&s, P0, good, i, vec![], pay).unwrap());
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
    assert_eq!(s.player(P0).hand.len(), 6);
    let discards: Vec<ObjectId> = s.player(P0).hand.iter().take(3).copied().collect();
    let s = choose(&s, P0, discards);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn groundshaker_sliver_gives_your_slivers_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GROUNDSHAKER_SLIVER, BLUR_SLIVER, BEAR_CUB])
        .battlefield(P1, &[BLUR_SLIVER])
        .build();
    let own = s.find_on_battlefield(P0, &BLUR_SLIVER).unwrap();
    let theirs = s.find_on_battlefield(P1, &BLUR_SLIVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let groundshaker = s.find_on_battlefield(P0, &GROUNDSHAKER_SLIVER).unwrap();
    assert!(s.has_keyword(groundshaker, Keyword::Trample));
    assert!(s.has_keyword(own, Keyword::Trample));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
    assert!(!s.has_keyword(cub, Keyword::Trample));
}

#[test]
fn groundskeeper_returns_a_basic_land_card_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GROUNDSKEEPER])
        .graveyard(P0, &[FOREST, CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let keeper = s.find_on_battlefield(P0, &GROUNDSKEEPER).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let wurm = s.find_in_graveyard(P0, &CRAW_WURM).unwrap();
    let i = ability_index(&s, keeper, "Return target basic land");
    assert!(
        activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            keeper,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn growth_cycle_gets_more_for_each_growth_cycle_in_your_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GROWTH_CYCLE])
        .graveyard(P0, &[GROWTH_CYCLE, GROWTH_CYCLE])
        .graveyard(P1, &[GROWTH_CYCLE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GROWTH_CYCLE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    // +3/+3, and +2/+2 for each of the two in your graveyard.
    assert_eq!(power(&s, cub), 9);
    assert_eq!(toughness(&s, cub), 9);
}

#[test]
fn healer_of_the_glade_gains_three_life() {
    let s = Scenario::new()
        .hand(P0, &[HEALER_OF_THE_GLADE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast_creature(&s, &HEALER_OF_THE_GLADE);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn herald_of_the_pantheon_discounts_enchantments_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[HERALD_OF_THE_PANTHEON])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[PACIFISM])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &PACIFISM,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn heroic_intervention_protects_your_permanents() {
    let s = Scenario::new()
        .hand(P0, &[HEROIC_INTERVENTION])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HEROIC_INTERVENTION,
        vec![],
        Payment::from_pool(),
    ));
    for id in [cub, forest] {
        assert!(s.has_keyword(id, Keyword::Hexproof));
        assert!(s.has_keyword(id, Keyword::Indestructible));
    }
    assert!(!s.has_keyword(lions, Keyword::Indestructible));
}

#[test]
fn highland_game_gains_two_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[HIGHLAND_GAME])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let game = s.find_on_battlefield(P0, &HIGHLAND_GAME).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(game)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &HIGHLAND_GAME).is_some());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn hornet_nest_makes_an_insect_per_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[HORNET_NEST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nest = s.find_on_battlefield(P0, &HORNET_NEST).unwrap();
    assert!(s.has_keyword(nest, Keyword::Defender));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(nest)],
        Payment::from_pool(),
    ));
    // It died of the damage; its trigger still makes the tokens.
    assert!(s.find_in_graveyard(P0, &HORNET_NEST).is_some());
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Insect Token"), 2);
    let insect = s.find_on_battlefield_named(P0, "Insect Token").unwrap();
    assert!(s.has_keyword(insect, Keyword::Flying));
    assert!(s.has_keyword(insect, Keyword::Deathtouch));
}

#[test]
fn hornet_queen_makes_four_insects() {
    let s = Scenario::new()
        .hand(P0, &[HORNET_QUEEN])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = cast_creature(&s, &HORNET_QUEEN);
    let queen = s.find_on_battlefield(P0, &HORNET_QUEEN).unwrap();
    assert!(s.has_keyword(queen, Keyword::Flying));
    assert!(s.has_keyword(queen, Keyword::Deathtouch));
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Insect Token"), 4);
}

#[test]
fn hornet_sting_deals_one_damage() {
    let s = Scenario::new()
        .hand(P0, &[HORNET_STING])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORNET_STING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn howl_of_the_night_pack_makes_a_wolf_per_forest_you_control() {
    let s = Scenario::new()
        .hand(P0, &[HOWL_OF_THE_NIGHT_PACK])
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOWL_OF_THE_NIGHT_PACK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&s, P0, "Wolf Token"), 3);
}

#[test]
fn howling_giant_makes_two_wolves() {
    let s = Scenario::new()
        .hand(P0, &[HOWLING_GIANT])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = cast_creature(&s, &HOWLING_GIANT);
    let giant = s.find_on_battlefield(P0, &HOWLING_GIANT).unwrap();
    assert!(s.has_keyword(giant, Keyword::Reach));
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Wolf Token"), 2);
}

#[test]
fn hungering_hydra_enters_with_x_counters_and_grows_when_damaged() {
    let s = Scenario::new()
        .hand(P0, &[HUNGERING_HYDRA, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HUNGERING_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &HUNGERING_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, hydra), 5);
}

#[test]
fn hungering_hydra_cant_be_blocked_by_more_than_one_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HUNGERING_HYDRA])
        .counters(P0, &HUNGERING_HYDRA, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .build();
    let hydra = s.find_on_battlefield(P0, &HUNGERING_HYDRA).unwrap();
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[hydra], P1));
    let double = GameAction::declare_blockers(
        P1,
        cubs.iter()
            .map(|c| BlockDeclaration {
                blocker: *c,
                attacker: hydra,
            })
            .collect(),
    )
    .build();
    assert!(apply(&s, double, &ApplyFlags::NONE).is_err());
    block(&s, P1, cubs[0], hydra);
}

#[test]
fn hungry_mist_is_sacrificed_unless_you_pay_gg() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[HUNGRY_MIST, FOREST, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let paid = pay(&s, P0, Some(Payment::tap(&forests)));
    assert!(paid.find_on_battlefield(P0, &HUNGRY_MIST).is_some());
    let declined = pay(&s, P0, None);
    assert!(declined.find_in_graveyard(P0, &HUNGRY_MIST).is_some());
}

#[test]
fn hunt_the_weak_adds_a_counter_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[HUNT_THE_WEAK])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNT_THE_WEAK,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, mine), 1);
    assert_eq!(s.object(mine).unwrap().damage, 2);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn hunted_wumpus_lets_the_opponent_put_a_creature_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[HUNTED_WUMPUS])
        .hand(P1, &[CRAW_WURM, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_in_hand(P1, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast_creature(&s, &HUNTED_WUMPUS));
    // Only the creature card is offered, to the opponent.
    assert_eq!(card_candidates(&s), vec![wurm]);
    let taken = choose(&s, P1, vec![wurm]);
    let wurm = taken.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    assert_eq!(taken.object(wurm).unwrap().controller, P1);
    // "May": they can decline.
    let declined = choose(&s, P1, vec![]);
    assert!(declined.find_in_hand(P1, &CRAW_WURM).is_some());
}

#[test]
fn hunters_ambush_prevents_combat_damage_from_nongreen_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HUNTERS_AMBUSH])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &HUNTERS_AMBUSH, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = through_end_of_combat(&attack(&s, P0, &[cub, lions], P1));
    // Only the green Bear Cub's 2 damage is dealt.
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn hunters_edge_adds_a_counter_then_deals_damage_one_sidedly() {
    let s = Scenario::new()
        .hand(P0, &[HUNTERS_EDGE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // The second target must be a creature you don't control.
    assert!(
        try_cast(
            &s,
            P0,
            &HUNTERS_EDGE,
            vec![Target::Object(mine), Target::Object(mine)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUNTERS_EDGE,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, mine), 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn hunters_feast_gains_six_for_each_target_player() {
    let s = Scenario::new()
        .hand(P0, &[HUNTERS_FEAST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let both = resolve_top(&cast(
        &s,
        P0,
        &HUNTERS_FEAST,
        vec![Target::Player(P0), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(both.player(P0).life, 26);
    assert_eq!(both.player(P1).life, 26);
    let one = resolve_top(&cast(
        &s,
        P0,
        &HUNTERS_FEAST,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(one.player(P0).life, 26);
    assert_eq!(one.player(P1).life, 20);
}

#[test]
fn ice_storm_destroys_a_land() {
    let s = Scenario::new()
        .hand(P0, &[ICE_STORM])
        .battlefield(P1, &[FOREST, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ICE_STORM,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ICE_STORM,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

#[test]
fn into_the_wilds_may_put_a_land_from_the_top_onto_the_battlefield() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[INTO_THE_WILDS])
        .library(P0, &[FOREST, BEAR_CUB])
        .unknown_library(P1, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn invasive_species_returns_another_permanent_you_control() {
    let s = Scenario::new()
        .hand(P0, &[INVASIVE_SPECIES])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast_creature(&s, &INVASIVE_SPECIES));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield(P0, &INVASIVE_SPECIES).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn invigorating_surge_adds_a_counter_then_doubles_them() {
    let s = Scenario::new()
        .hand(P0, &[INVIGORATING_SURGE])
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INVIGORATING_SURGE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(plus_counters(&s, cub), 6);
}

#[test]
fn vanilla_creatures_have_their_printed_size() {
    for (card, p, t) in [(IRONROOT_TREEFOLK, 3, 5), (KALONIAN_TUSKER, 3, 3)] {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&card))
            .build();
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert_eq!((power(&s, id), toughness(&s, id)), (p, t));
    }
}

#[test]
fn jade_mage_makes_a_saproling() {
    let s = Scenario::new()
        .battlefield(P0, &[JADE_MAGE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mage = s.find_on_battlefield(P0, &JADE_MAGE).unwrap();
    let i = ability_index(&s, mage, "Saproling");
    let s = resolve_top(&activate(&s, P0, mage, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(named_count(&s, P0, "Saproling Token"), 1);
}

#[test]
fn johtull_wurm_shrinks_for_each_blocker_beyond_the_first() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JOHTULL_WURM])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let wurm = s.find_on_battlefield(P0, &JOHTULL_WURM).unwrap();
    let cubs = s.find_all_on_battlefield(P1, &BEAR_CUB);
    let s = to_blockers(&attack(&s, P0, &[wurm], P1));
    let triple = blocks(&s, &[(cubs[0], wurm), (cubs[1], wurm), (cubs[2], wurm)]);
    let triple = resolve_top(&triple);
    assert_eq!((power(&triple, wurm), toughness(&triple, wurm)), (2, 4));
    let single = resolve_top(&blocks(&s, &[(cubs[0], wurm)]));
    assert_eq!((power(&single, wurm), toughness(&single, wurm)), (6, 6));
}

/// Johtull Wurm whose only blocker is gone as the ability resolves: no
/// creature is beyond the first, and it doesn't grow (rule 107.1b).
#[test]
fn johtull_wurm_stays_as_it_is_with_no_blocker_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JOHTULL_WURM, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[SHOCK])
        .build();
    let wurm = s.find_on_battlefield(P0, &JOHTULL_WURM).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[wurm], P1));
    let s = blocks(&s, &[(cub, wurm)]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::tap(&[mountain]),
    ));
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (6, 6));
}

#[test]
fn joiner_adept_lets_your_lands_tap_for_any_color() {
    let s = Scenario::new()
        .battlefield(P0, &[JOINER_ADEPT, FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    // Ability 0 is the Forest's own, 1 the granted one.
    let s = activate_for_mana(&s, P0, forest, 1, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn jolrael_makes_a_cat_on_your_second_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLRAEL_MWONVULI_RECLUSE])
        .hand(P0, &[DIVINATION])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Cat Token"), 1);
}

#[test]
fn jolrael_sets_your_creatures_base_size_to_your_hand_size() {
    let s = Scenario::new()
        .battlefield(P0, &[JOLRAEL_MWONVULI_RECLUSE, CRAW_WURM])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_hand(P0, 3)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 6)
        .build();
    let jolrael = s
        .find_on_battlefield(P0, &JOLRAEL_MWONVULI_RECLUSE)
        .unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, jolrael, "base power and toughness");
    let s = resolve_top(&activate(&s, P0, jolrael, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, jolrael), toughness(&s, jolrael)), (3, 3));
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (3, 3));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (2, 2));
}

#[test]
fn kalonian_behemoth_has_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[KALONIAN_BEHEMOTH])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let behemoth = s.find_on_battlefield(P0, &KALONIAN_BEHEMOTH).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &GIANT_GROWTH,
            vec![Target::Object(behemoth)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn kalonian_hydra_enters_with_four_counters() {
    let s = Scenario::new()
        .hand(P0, &[KALONIAN_HYDRA])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = cast_creature(&s, &KALONIAN_HYDRA);
    let hydra = s.find_on_battlefield(P0, &KALONIAN_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 4);
    assert!(s.has_keyword(hydra, Keyword::Trample));
}

#[test]
fn kalonian_hydra_doubles_the_counters_on_each_creature_you_control() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KALONIAN_HYDRA, BEAR_CUB])
        .counters(P0, &KALONIAN_HYDRA, CounterKind::PlusOnePlusOne, 4)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .counters(P1, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &KALONIAN_HYDRA).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&attack(&s, P0, &[hydra], P1));
    assert_eq!(plus_counters(&s, hydra), 8);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn kalonian_twingrove_and_its_token_count_your_forests() {
    let s = Scenario::new()
        .hand(P0, &[KALONIAN_TWINGROVE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = cast_creature(&s, &KALONIAN_TWINGROVE);
    let grove = s.find_on_battlefield(P0, &KALONIAN_TWINGROVE).unwrap();
    assert_eq!((power(&s, grove), toughness(&s, grove)), (3, 3));
    let s = resolve_top(&s);
    let token = s
        .find_on_battlefield_named(P0, "Treefolk Warrior Token")
        .unwrap();
    assert_eq!((power(&s, token), toughness(&s, token)), (3, 3));
}

#[test]
fn kavu_climber_draws_a_card_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[KAVU_CLIMBER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_creature(&s, &KAVU_CLIMBER));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn killer_bees_fly_and_pump_for_g() {
    let s = Scenario::new()
        .battlefield(P0, &[KILLER_BEES])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bees = s.find_on_battlefield(P0, &KILLER_BEES).unwrap();
    assert!(s.has_keyword(bees, Keyword::Flying));
    let i = ability_index(&s, bees, "+1/+1");
    let s = resolve_top(&activate(&s, P0, bees, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, bees, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, bees), toughness(&s, bees)), (2, 3));
}

#[test]
fn king_cheetah_can_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[KING_CHEETAH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &KING_CHEETAH, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &KING_CHEETAH).is_some());
}

#[test]
fn land_leeches_have_first_strike() {
    let s = Scenario::new().battlefield(P0, &[LAND_LEECHES]).build();
    let leeches = s.find_on_battlefield(P0, &LAND_LEECHES).unwrap();
    assert!(s.has_keyword(leeches, Keyword::FirstStrike));
    assert_eq!((power(&s, leeches), toughness(&s, leeches)), (2, 2));
}

/// "When enchanted land becomes tapped, destroy it. That land's controller
/// may attach this Aura to a land of their choice."
#[test]
fn kudzu_destroys_the_tapped_land_and_its_controller_may_move_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .attached(P0, &KUDZU, P1, &FOREST)
        .build();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let kudzu = s.find_on_battlefield(P0, &KUDZU).unwrap();
    let host = s.object(kudzu).unwrap().attached_to.unwrap();
    let other = *forests.iter().find(|f| **f != host).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = activate(&s, P1, host, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    // The land's controller (P1) chooses, here the Aura's controller's land.
    let moved = option(&s, P1, 1);
    let moved = choose(&moved, P1, vec![mountain]);
    assert_eq!(moved.object(kudzu).unwrap().attached_to, Some(mountain));
    assert!(moved.find_on_battlefield(P1, &FOREST) == Some(other));
    // Declined: the Aura goes to the graveyard with nothing to enchant.
    let declined = option(&s, P1, 0);
    assert!(declined.find_in_graveyard(P0, &KUDZU).is_some());
}

#[test]
fn lay_of_the_land_fetches_a_basic_land_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[LAY_OF_THE_LAND])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LAY_OF_THE_LAND,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn leaf_gilder_taps_for_g() {
    let s = Scenario::new().battlefield(P0, &[LEAF_GILDER]).build();
    let gilder = s.find_on_battlefield(P0, &LEAF_GILDER).unwrap();
    let s = activate(&s, P0, gilder, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn leafkin_druid_adds_gg_with_four_creatures() {
    let tap = |others: &[OracleId]| {
        let s = Scenario::new()
            .battlefield(P0, &[LEAFKIN_DRUID])
            .battlefield(P0, others)
            .battlefield(P1, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
            .build();
        let druid = s.find_on_battlefield(P0, &LEAFKIN_DRUID).unwrap();
        let s = activate(&s, P0, druid, 0, vec![], Payment::default()).unwrap();
        s.player(P0).mana_pool.get(ManaType::Green)
    };
    assert_eq!(tap(&[BEAR_CUB, BEAR_CUB]), 1);
    assert_eq!(tap(&[BEAR_CUB, BEAR_CUB, BEAR_CUB]), 2);
}

#[test]
fn ley_druid_untaps_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[LEY_DRUID])
        .battlefield_tapped(P1, &[FOREST])
        .build();
    let druid = s.find_on_battlefield(P0, &LEY_DRUID).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let i = ability_index(&s, druid, "Untap target land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            druid,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn leyline_of_abundance_adds_g_for_creature_mana_and_grows_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_ABUNDANCE, LLANOWAR_ELVES, FOREST])
        .build();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, elves, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3, "a land");

    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_ABUNDANCE, BEAR_CUB, LLANOWAR_ELVES])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let leyline = s.find_on_battlefield(P0, &LEYLINE_OF_ABUNDANCE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let elves = s.find_on_battlefield(P0, &LLANOWAR_ELVES).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, leyline, "each creature you control");
    let s = resolve_top(&activate(&s, P0, leyline, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(plus_counters(&s, cub), 1);
    assert_eq!(plus_counters(&s, elves), 1);
    assert_eq!(plus_counters(&s, theirs), 0);
}

#[test]
fn leyline_of_vitality_begins_the_game_on_the_battlefield() {
    let mut deck0: Vec<OracleId> = vec![LEYLINE_OF_VITALITY];
    deck0.extend(vec![FOREST; 20]);
    let g = Game::new(&deck0, &[FOREST; 20]);
    let leyline = g.hand(P0, &LEYLINE_OF_VITALITY);
    let s = choose(&g.s, P0, vec![leyline]);
    assert!(s.find_on_battlefield(P0, &LEYLINE_OF_VITALITY).is_some());
}

#[test]
fn leyline_of_vitality_toughens_your_creatures_and_may_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[LEYLINE_OF_VITALITY, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mine = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!(toughness(&s, mine), 3);
    assert_eq!(toughness(&s, theirs), 2);
    let s = resolve_top(&cast_creature(&s, &GRIZZLY_BEARS));
    assert_eq!(option(&s, P0, 1).player(P0).life, 21);
    assert_eq!(option(&s, P0, 0).player(P0).life, 20);
}

#[test]
fn lhurgoyf_counts_creature_cards_in_all_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[LHURGOYF])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .graveyard(P1, &[CRAW_WURM])
        .build();
    let goyf = s.find_on_battlefield(P0, &LHURGOYF).unwrap();
    assert_eq!((power(&s, goyf), toughness(&s, goyf)), (2, 3));
}

#[test]
fn life_goes_on_gains_eight_if_a_creature_died() {
    let gain = |died: bool| {
        let s = Scenario::new()
            .creature_died_this_turn(died)
            .hand(P0, &[LIFE_GOES_ON])
            .mana(P0, ManaType::Green, 1)
            .build();
        let s = resolve_top(&cast(&s, P0, &LIFE_GOES_ON, vec![], Payment::from_pool()));
        s.player(P0).life
    };
    assert_eq!(gain(false), 24);
    assert_eq!(gain(true), 28);
}

#[test]
fn lifes_legacy_draws_the_sacrificed_creatures_power() {
    let s = Scenario::new()
        .hand(P0, &[LIFES_LEGACY])
        .battlefield(P0, &[CRAW_WURM])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    // The sacrifice is required.
    assert!(try_cast(&s, P0, &LIFES_LEGACY, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFES_LEGACY,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(wurm)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
    assert_eq!(s.player(P0).hand.len(), 6);
}

#[test]
fn lifeforce_counters_a_black_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFEFORCE])
        .hand(P0, &[DARK_RITUAL, GIANT_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 3)
        .build();
    let lifeforce = s.find_on_battlefield(P0, &LIFEFORCE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, lifeforce, "Counter target black spell");
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let growth = spell_at(&s, 0);
    assert!(
        activate(
            &s,
            P0,
            lifeforce,
            i,
            vec![Target::Object(growth)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&s);
    let s = cast(&s, P0, &DARK_RITUAL, vec![], Payment::from_pool());
    let ritual = spell_at(&s, 0);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lifeforce,
            i,
            vec![Target::Object(ritual)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &DARK_RITUAL).is_some());
    assert_eq!(s.stack.len(), 0);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 0);
}

#[test]
fn lifelace_turns_a_permanent_green() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[LIFELACE])
        .mana(P0, ManaType::Green, 1)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIFELACE,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.characteristics(lions).unwrap().colors,
        vec![mtg_engine::mana::Color::Green]
    );
}

#[test]
fn living_artifact_stores_damage_as_vitality_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[ORNITHOPTER])
        .attached(P0, &LIVING_ARTIFACT, P0, &ORNITHOPTER)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let aura = s.find_on_battlefield(P0, &LIVING_ARTIFACT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let vitality = CounterKind::Named("vitality".to_string());
    assert_eq!(s.object(aura).unwrap().counter(&vitality), 2);
}

#[test]
fn living_artifact_may_trade_a_vitality_counter_for_life_each_upkeep() {
    let vitality = CounterKind::Named("vitality".to_string());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ORNITHOPTER])
        .attached(P0, &LIVING_ARTIFACT, P0, &ORNITHOPTER)
        .counters(P0, &LIVING_ARTIFACT, vitality.clone(), 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let aura = s.find_on_battlefield(P0, &LIVING_ARTIFACT).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let taken = option(&s, P0, 1);
    assert_eq!(taken.player(P0).life, 21);
    assert_eq!(taken.object(aura).unwrap().counter(&vitality), 1);
    let declined = option(&s, P0, 0);
    assert_eq!(declined.player(P0).life, 20);
    assert_eq!(declined.object(aura).unwrap().counter(&vitality), 2);
}

#[test]
fn living_lands_makes_every_forest_a_1_1_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LIVING_LANDS, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .build();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let c = s.characteristics(theirs).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert_eq!((power(&s, theirs), toughness(&s, theirs)), (1, 1));
    assert!(
        !s.characteristics(mountain)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

#[test]
fn living_terrain_makes_the_enchanted_land_a_5_6_treefolk() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &LIVING_TERRAIN, P0, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Treefolk"));
    assert_eq!(c.colors, vec![mtg_engine::mana::Color::Green]);
    assert_eq!((power(&s, forest), toughness(&s, forest)), (5, 6));
}

#[test]
fn living_totem_may_put_a_counter_on_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_TOTEM])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_creature(&s, &LIVING_TOTEM);
    let totem = s.find_on_battlefield(P0, &LIVING_TOTEM).unwrap();
    assert!(s.has_keyword(totem, Keyword::Convoke));
    // "Another": not itself.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(totem)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(plus_counters(&option(&s, P0, 1), cub), 1);
    assert_eq!(plus_counters(&option(&s, P0, 0), cub), 0);
}

#[test]
fn llanowar_behemoth_grows_by_tapping_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_BEHEMOTH, BEAR_CUB])
        .build();
    let behemoth = s.find_on_battlefield(P0, &LLANOWAR_BEHEMOTH).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, behemoth, "Tap an untapped creature");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            behemoth,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![cub])],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.object(cub).unwrap().tapped);
    assert_eq!((power(&s, behemoth), toughness(&s, behemoth)), (5, 5));
}

#[test]
fn llanowar_empath_scries_then_takes_a_revealed_creature() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_EMPATH])
        .library(P0, &[FOREST, BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast_creature(&s, &LLANOWAR_EMPATH));
    // Forest to the bottom: Bear Cub is revealed and taken.
    let bottomed = choose(&s, P0, vec![forest]);
    assert!(bottomed.find_in_hand(P0, &BEAR_CUB).is_some());
    // Forest stays on top: a land, so it stays there.
    let kept = keep_all(&s);
    assert!(kept.player(P0).hand.is_empty());
    assert_eq!(kept.player(P0).library.first(), Some(&forest));
}

#[test]
fn llanowar_sentinel_may_pay_to_fetch_another_sentinel() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_SENTINEL])
        .library(P0, &[FOREST, LLANOWAR_SENTINEL])
        .mana(P0, ManaType::Green, 5)
        .build();
    let fetched = find_in_library(&s, P0, &LLANOWAR_SENTINEL).unwrap();
    let s = resolve_top(&cast_creature(&s, &LLANOWAR_SENTINEL));
    let declined = pay(&s, P0, None);
    assert_eq!(
        declined
            .find_all_on_battlefield(P0, &LLANOWAR_SENTINEL)
            .len(),
        1
    );
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(card_candidates(&s), vec![fetched]);
    let s = choose(&s, P0, vec![fetched]);
    assert_eq!(s.find_all_on_battlefield(P0, &LLANOWAR_SENTINEL).len(), 2);
}

#[test]
fn llanowar_visionary_draws_and_taps_for_g() {
    let s = Scenario::new()
        .hand(P0, &[LLANOWAR_VISIONARY])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_creature(&s, &LLANOWAR_VISIONARY));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = Scenario::new()
        .battlefield(P0, &[LLANOWAR_VISIONARY])
        .build();
    let visionary = s.find_on_battlefield(P0, &LLANOWAR_VISIONARY).unwrap();
    let i = s
        .abilities_of(visionary)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, visionary, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

/// Ruling: with no target cards (or all of them illegal), the target player
/// just shuffles their library, not the Shaman's controller.
#[test]
fn loaming_shaman_shuffles_the_target_players_library_with_no_cards() {
    let s = Scenario::new()
        .hand(P0, &[LOAMING_SHAMAN])
        .graveyard(P1, &[BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .library(P1, &[SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_creature(&s, &LOAMING_SHAMAN);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    let shuffled: Vec<PlayerId> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::Shuffled { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, vec![P1], "the target player shuffled, once");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn loaming_shaman_shuffles_target_cards_back_into_their_owners_library() {
    let s = Scenario::new()
        .hand(P0, &[LOAMING_SHAMAN])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[BEAR_CUB, SHOCK, CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = cast_creature(&s, &LOAMING_SHAMAN);
    // The cards must come from the target player's graveyard.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Player(P1), Target::Object(forest)],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![
            Target::Player(P1),
            Target::Object(cub),
            Target::Object(shock),
        ],
    ));
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    assert!(find_in_library(&s, P1, &BEAR_CUB).is_some());
    assert!(find_in_library(&s, P1, &SHOCK).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn lurking_predators_puts_a_revealed_creature_onto_the_battlefield() {
    let position = |top: OracleId| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[LURKING_PREDATORS])
            .library(P0, &[top, CRAW_WURM])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let cast_shock = |s: &GameState| {
        cast(
            s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
    };
    let s = cast_shock(&position(BEAR_CUB));
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());

    // Not a creature: it may go to the bottom.
    let s = resolve_top(&cast_shock(&position(FOREST)));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let bottomed = option(&s, P0, 1);
    assert_eq!(bottomed.player(P0).library.last(), Some(&forest));
    let kept = option(&s, P0, 0);
    assert_eq!(kept.player(P0).library.first(), Some(&forest));
}

#[test]
fn managorger_hydra_grows_whenever_a_player_casts_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MANAGORGER_HYDRA, BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &MANAGORGER_HYDRA).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(hydra, Keyword::Trample));
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, hydra), 1);

    // An opponent's spell too.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[MANAGORGER_HYDRA])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &MANAGORGER_HYDRA).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, hydra), 1);
}

#[test]
fn manaweft_sliver_gives_slivers_you_control_any_color_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[MANAWEFT_SLIVER, MEGANTIC_SLIVER, BEAR_CUB])
        .battlefield(P1, &[MEGANTIC_SLIVER])
        .build();
    let megantic = s.find_on_battlefield(P0, &MEGANTIC_SLIVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &MEGANTIC_SLIVER).unwrap();
    let mana_ability = |id: ObjectId| {
        s.abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
    };
    assert!(mana_ability(cub).is_none());
    assert!(mana_ability(theirs).is_none());
    let i = mana_ability(megantic).unwrap();
    let s = activate_for_mana(&s, P0, megantic, i, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
}

#[test]
fn mantle_of_webs_gives_plus_one_plus_three_and_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &MANTLE_OF_WEBS, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, cub), toughness(&s, cub)), (3, 5));
    assert!(s.has_keyword(cub, Keyword::Reach));
}

#[test]
fn maro_counts_the_cards_in_your_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MARO])
        .unknown_hand(P0, 3)
        .unknown_hand(P1, 5)
        .build();
    let maro = s.find_on_battlefield(P0, &MARO).unwrap();
    assert_eq!((power(&s, maro), toughness(&s, maro)), (3, 3));
}

#[test]
fn marsh_viper_poisons_the_player_it_damages() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARSH_VIPER])
        .build();
    let viper = s.find_on_battlefield(P0, &MARSH_VIPER).unwrap();
    let s = through_end_of_combat(&attack(&s, P0, &[viper], P1));
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P1).poison(), 2);
    assert_eq!(s.player(P0).poison(), 0);
}

#[test]
fn megantic_sliver_pumps_slivers_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[MEGANTIC_SLIVER, MANAWEFT_SLIVER, BEAR_CUB])
        .battlefield(P1, &[MANAWEFT_SLIVER])
        .build();
    let megantic = s.find_on_battlefield(P0, &MEGANTIC_SLIVER).unwrap();
    let mine = s.find_on_battlefield(P0, &MANAWEFT_SLIVER).unwrap();
    let theirs = s.find_on_battlefield(P1, &MANAWEFT_SLIVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, megantic), toughness(&s, megantic)), (6, 6));
    assert_eq!((power(&s, mine), toughness(&s, mine)), (4, 4));
    assert_eq!((power(&s, theirs), toughness(&s, theirs)), (1, 1));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (2, 2));
}

#[test]
fn might_weaver_gives_a_red_or_white_creature_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[MIGHT_WEAVER, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let weaver = s.find_on_battlefield(P0, &MIGHT_WEAVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let i = ability_index(&s, weaver, "gains trample");
    assert!(
        activate(
            &s,
            P0,
            weaver,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            weaver,
            i,
            vec![Target::Object(lions)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(lions, Keyword::Trample));
}

#[test]
fn might_of_oaks_and_monstrous_growth_pump_a_creature() {
    for (card, n) in [(MIGHT_OF_OAKS, 7), (MONSTROUS_GROWTH, 4)] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .battlefield(P0, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 4)
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        ));
        assert_eq!((power(&s, cub), toughness(&s, cub)), (2 + n, 2 + n));
    }
}

#[test]
fn might_of_the_masses_counts_creatures_you_control() {
    let s = Scenario::new()
        .hand(P0, &[MIGHT_OF_THE_MASSES])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIGHT_OF_THE_MASSES,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
}

#[test]
fn keyword_creatures_mammoth_spider_mist_leopard_mirri_and_moss_monster() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MAMMOTH_SPIDER,
                MIST_LEOPARD,
                MIRRI_CAT_WARRIOR,
                MOSS_MONSTER,
            ],
        )
        .build();
    let spider = s.find_on_battlefield(P0, &MAMMOTH_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert_eq!((power(&s, spider), toughness(&s, spider)), (3, 5));
    let leopard = s.find_on_battlefield(P0, &MIST_LEOPARD).unwrap();
    assert!(s.has_keyword(leopard, Keyword::Shroud));
    let mirri = s.find_on_battlefield(P0, &MIRRI_CAT_WARRIOR).unwrap();
    for k in [
        Keyword::FirstStrike,
        Keyword::Forestwalk,
        Keyword::Vigilance,
    ] {
        assert!(s.has_keyword(mirri, k));
    }
    let monster = s.find_on_battlefield(P0, &MOSS_MONSTER).unwrap();
    assert_eq!((power(&s, monster), toughness(&s, monster)), (3, 6));
}

#[test]
fn mitotic_slime_splits_into_oozes_that_split_again() {
    let s = Scenario::new()
        .battlefield(P0, &[MITOTIC_SLIME])
        .hand(P0, &[DOOM_BLADE, SHOCK])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let slime = s.find_on_battlefield(P0, &MITOTIC_SLIME).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOOM_BLADE,
        vec![Target::Object(slime)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Ooze Token"), 2);
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    assert_eq!((power(&s, ooze), toughness(&s, ooze)), (2, 2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ooze)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    // One 2/2 left, and two 1/1s.
    assert_eq!(named_count(&s, P0, "Ooze Token"), 3);
    let small = s
        .permanents()
        .filter(|o| o.card.name == "Ooze Token" && s.power(o.id) == Some(1))
        .count();
    assert_eq!(small, 2);
}

#[test]
fn molimo_counts_the_lands_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLIMO_MARO_SORCERER, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[FOREST])
        .build();
    let molimo = s.find_on_battlefield(P0, &MOLIMO_MARO_SORCERER).unwrap();
    assert!(s.has_keyword(molimo, Keyword::Trample));
    assert_eq!((power(&s, molimo), toughness(&s, molimo)), (3, 3));
}

#[test]
fn mwonvuli_beast_tracker_puts_a_keyworded_creature_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MWONVULI_BEAST_TRACKER])
        .library(P0, &[CRAW_WURM, BEAR_CUB, MAMMOTH_SPIDER, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let spider = find_in_library(&s, P0, &MAMMOTH_SPIDER).unwrap();
    let s = resolve_top(&cast_creature(&s, &MWONVULI_BEAST_TRACKER));
    assert_eq!(card_candidates(&s), vec![spider]);
    let s = choose(&s, P0, vec![spider]);
    assert_eq!(s.player(P0).library.first(), Some(&spider));
}

#[test]
fn nantuko_disciple_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[NANTUKO_DISCIPLE, BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let disciple = s.find_on_battlefield(P0, &NANTUKO_DISCIPLE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, disciple, "+2/+2");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            disciple,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(disciple).unwrap().tapped);
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
}

#[test]
fn primeval_titan_fetches_two_lands_tapped_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[PRIMEVAL_TITAN])
        .library(P0, &[FOREST, BEAR_CUB, MOUNTAIN])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast_creature(&s, &PRIMEVAL_TITAN));
    let titan = s.find_on_battlefield(P0, &PRIMEVAL_TITAN).unwrap();
    assert!(s.has_keyword(titan, Keyword::Trample));
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    assert_eq!(card_candidates(&s).len(), 2);
    let s = choose(&s, P0, vec![forest, mountain]);
    for land in [FOREST, MOUNTAIN] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
}

#[test]
fn primeval_titan_fetches_lands_when_it_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PRIMEVAL_TITAN])
        .library(P0, &[FOREST, FOREST])
        .build();
    let titan = s.find_on_battlefield(P0, &PRIMEVAL_TITAN).unwrap();
    let s = resolve_top(&attack(&s, P0, &[titan], P1));
    let s = option(&s, P0, 1);
    let s = take_all(&s);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
}

#[test]
fn primordial_hydra_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[PRIMORDIAL_HYDRA])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &PRIMORDIAL_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &PRIMORDIAL_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
    assert!(!s.has_keyword(hydra, Keyword::Trample));
}

#[test]
fn primordial_hydra_doubles_its_counters_each_upkeep_and_gains_trample_at_ten() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[PRIMORDIAL_HYDRA])
        .counters(P0, &PRIMORDIAL_HYDRA, CounterKind::PlusOnePlusOne, 5)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    let hydra = s.find_on_battlefield(P0, &PRIMORDIAL_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 10);
    assert!(s.has_keyword(hydra, Keyword::Trample));
}

#[test]
fn prized_unicorn_must_be_blocked_by_every_able_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PRIZED_UNICORN])
        .battlefield(P1, &[BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let unicorn = s.find_on_battlefield(P0, &PRIZED_UNICORN).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = to_blockers(&attack(&s, P0, &[unicorn], P1));
    // Rule 509.1c: both must block it.
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(P1, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = blocks(&s, &[(cub, unicorn), (lions, unicorn)]);
    assert!(s.object(unicorn).unwrap().blocked);
}

#[test]
fn prodigious_growth_gives_seven_seven_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[PRODIGIOUS_GROWTH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRODIGIOUS_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (9, 9));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

#[test]
fn pulse_of_murasa_returns_a_creature_card_from_any_graveyard_and_gains_six() {
    let s = Scenario::new()
        .hand(P0, &[PULSE_OF_MURASA])
        .graveyard(P1, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let bolt = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    // An instant card isn't a creature or land card.
    assert!(
        try_cast(
            &s,
            P0,
            &PULSE_OF_MURASA,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULSE_OF_MURASA,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).life, 26);
}

#[test]
fn pulse_of_murasa_returns_a_land_card() {
    let s = Scenario::new()
        .hand(P0, &[PULSE_OF_MURASA])
        .graveyard(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PULSE_OF_MURASA,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn quirion_dryad_grows_from_nongreen_spells_only() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GIANT_GROWTH])
        .battlefield(P0, &[QUIRION_DRYAD])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let dryad = s.find_on_battlefield(P0, &QUIRION_DRYAD).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(plus_counters(&s, dryad), 1);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(dryad)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn rabid_bite_has_your_creature_bite_theirs() {
    let s = Scenario::new()
        .hand(P0, &[RABID_BITE])
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // The second target must be a creature you don't control.
    assert!(
        try_cast(
            &s,
            P0,
            &RABID_BITE,
            vec![Target::Object(wurm), Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RABID_BITE,
        vec![Target::Object(wurm), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 0);
}

#[test]
fn rabid_wombat_gets_two_two_for_each_aura_on_it() {
    let s = Scenario::new()
        .battlefield(P0, &[RABID_WOMBAT])
        .attached(P0, &CARAPACE, P0, &RABID_WOMBAT)
        .attached(P0, &CARAPACE, P0, &RABID_WOMBAT)
        .build();
    let wombat = s.find_on_battlefield(P0, &RABID_WOMBAT).unwrap();
    assert!(s.has_keyword(wombat, Keyword::Vigilance));
    // 0/1, +4/+4 from two Auras, +0/+4 from the Carapaces themselves.
    assert_eq!((power(&s, wombat), toughness(&s, wombat)), (4, 9));
}

#[test]
fn radjan_spirit_makes_a_creature_lose_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[RADJAN_SPIRIT])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let spirit = s.find_on_battlefield(P0, &RADJAN_SPIRIT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, spirit, "loses flying");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            spirit,
            i,
            vec![Target::Object(angel)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.object(spirit).unwrap().tapped);
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(s.has_keyword(angel, Keyword::Vigilance));
}

#[test]
fn rampant_growth_puts_a_basic_land_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[RAMPANT_GROWTH])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &RAMPANT_GROWTH, vec![], Payment::from_pool()));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
}

#[test]
fn rancor_pumps_and_returns_to_hand_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RANCOR, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RANCOR,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 2));
    assert!(s.has_keyword(cub, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    // Rancor went to the graveyard as a state-based action; its trigger
    // returns it.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &RANCOR).is_some());
}

#[test]
fn rangers_guile_pumps_and_grants_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[RANGERS_GUILE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RANGERS_GUILE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (3, 3));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
}

#[test]
fn rangers_path_puts_up_to_two_forests_tapped() {
    let s = Scenario::new()
        .hand(P0, &[RANGERS_PATH])
        .library(P0, &[FOREST, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &RANGERS_PATH, vec![], Payment::from_pool()));
    // Only the Forests can be found.
    assert_eq!(card_candidates(&s).len(), 2);
    let s = take_all(&s);
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    assert_eq!(forests.len(), 2);
    assert!(forests.iter().all(|f| s.object(*f).unwrap().tapped));
}

#[test]
fn reclaim_puts_a_card_from_your_graveyard_on_top() {
    let s = Scenario::new()
        .hand(P0, &[RECLAIM])
        .graveyard(P0, &[SERRA_ANGEL])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RECLAIM,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(s.object(top).unwrap().card.name, "Serra Angel");
}

#[test]
fn recollect_and_regrowth_return_a_card_from_your_graveyard() {
    for card in [RECOLLECT, REGROWTH] {
        let s = Scenario::new()
            .hand(P0, std::slice::from_ref(&card))
            .graveyard(P0, &[LIGHTNING_BOLT])
            .graveyard(P1, &[SHOCK])
            .mana(P0, ManaType::Green, 3)
            .build();
        let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
        let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
        // Only your graveyard.
        assert!(
            try_cast(
                &s,
                P0,
                &card,
                vec![Target::Object(shock)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &card,
            vec![Target::Object(bolt)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    }
}

#[test]
fn redwood_treefolk_is_a_three_six() {
    let s = Scenario::new().battlefield(P0, &[REDWOOD_TREEFOLK]).build();
    let treefolk = s.find_on_battlefield(P0, &REDWOOD_TREEFOLK).unwrap();
    assert_eq!((power(&s, treefolk), toughness(&s, treefolk)), (3, 6));
}

#[test]
fn regenerate_saves_a_creature_from_destruction() {
    let s = Scenario::new()
        .hand(P0, &[REGENERATE, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENERATE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let o = s.object(cub).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn regeneration_regenerates_the_enchanted_creature() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &REGENERATION, P0, &BEAR_CUB)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let aura = s.find_on_battlefield(P0, &REGENERATION).unwrap();
    let i = ability_index(&s, aura, "Regenerate");
    let s = resolve_top(&activate(&s, P0, aura, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let o = s.object(cub).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn restock_returns_two_cards_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[RESTOCK])
        .graveyard(P0, &[LIGHTNING_BOLT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    // Two different cards.
    assert!(
        try_cast(
            &s,
            P0,
            &RESTOCK,
            vec![Target::Object(bolt), Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTOCK,
        vec![Target::Object(bolt), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_graveyard(P0, &RESTOCK).is_none());
    exiled(&s, &RESTOCK);
}

#[test]
fn return_to_nature_destroys_an_enchantment_or_exiles_a_graveyard_card() {
    let s = Scenario::new()
        .hand(P0, &[RETURN_TO_NATURE])
        .battlefield(P1, &[PACIFISM])
        .graveyard(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 2)
        .build();
    let pacifism = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    // The artifact mode can't take an enchantment.
    assert!(
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &RETURN_TO_NATURE).unwrap())
                .targets(vec![Target::Object(pacifism)])
                .payment(Payment::from_pool())
                .mode(Some(0))
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let t = resolve_top(&cast_mode(
        &s,
        P0,
        &RETURN_TO_NATURE,
        vec![Target::Object(pacifism)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(t.find_in_graveyard(P1, &PACIFISM).is_some());
    let angel = s.find_in_graveyard(P1, &SERRA_ANGEL).unwrap();
    let t = resolve_top(&cast_mode(
        &s,
        P0,
        &RETURN_TO_NATURE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(2),
    ));
    exiled(&t, &SERRA_ANGEL);
}

#[test]
fn revive_returns_only_a_green_card() {
    let s = Scenario::new()
        .hand(P0, &[REVIVE])
        .graveyard(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REVIVE,
            vec![Target::Object(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REVIVE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn rhox_oracle_draws_a_card_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[RHOX_ORACLE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_creature(&s, &RHOX_ORACLE));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn vanilla_and_keyword_creatures_river_bear_to_scaled_wurm() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                RIVER_BEAR,
                ROOTBREAKER_WURM,
                RUMBLING_BALOTH,
                RUNECLAW_BEAR,
                RUSHWOOD_DRYAD,
                SACRED_WOLF,
                SCALED_WURM,
            ],
        )
        .build();
    let check = |card: &OracleId, pt: (i32, i32), keyword: Option<Keyword>| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        assert_eq!((power(&s, id), toughness(&s, id)), pt, "{card}");
        if let Some(k) = keyword {
            assert!(s.has_keyword(id, k), "{card}");
        }
    };
    check(&RIVER_BEAR, (3, 3), Some(Keyword::Islandwalk));
    check(&ROOTBREAKER_WURM, (6, 6), Some(Keyword::Trample));
    check(&RUMBLING_BALOTH, (4, 4), None);
    check(&RUNECLAW_BEAR, (2, 2), None);
    check(&RUSHWOOD_DRYAD, (2, 1), Some(Keyword::Forestwalk));
    check(&SACRED_WOLF, (3, 1), Some(Keyword::Hexproof));
    check(&SCALED_WURM, (7, 6), None);
}

#[test]
fn river_boa_islandwalks_and_regenerates() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[RIVER_BOA])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let boa = s.find_on_battlefield(P0, &RIVER_BOA).unwrap();
    assert!(s.has_keyword(boa, Keyword::Islandwalk));
    let i = ability_index(&s, boa, "Regenerate");
    let s = resolve_top(&activate(&s, P0, boa, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(boa)],
        Payment::from_pool(),
    ));
    let o = s.object(boa).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn roaring_primadox_returns_a_creature_you_control_each_upkeep() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ROARING_PRIMADOX, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let primadox = s.find_on_battlefield(P0, &ROARING_PRIMADOX).unwrap();
    // Only your own creatures, the Primadox among them.
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => {
            let mut c = candidates.clone();
            c.sort();
            let mut want = vec![cub, primadox];
            want.sort();
            assert_eq!(c, want);
        }
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
}

#[test]
fn root_maze_makes_artifacts_and_lands_enter_tapped() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, BEAR_CUB])
        .hand(P1, &[ORNITHOPTER])
        .battlefield(P0, &[ROOT_MAZE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(forest).unwrap().tapped);
    let s = cast_creature(&s, &BEAR_CUB);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.object(cub).unwrap().tapped);
    // An opponent's artifact too.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[ORNITHOPTER])
        .battlefield(P0, &[ROOT_MAZE])
        .build();
    let s = resolve_top(&cast(&s, P1, &ORNITHOPTER, vec![], Payment::from_pool()));
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    assert!(s.object(thopter).unwrap().tapped);
}

#[test]
fn root_snare_prevents_all_combat_damage_this_turn() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[ROOT_SNARE])
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[FOREST, FOREST])
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = attack(&s, P0, &[wurm], P1);
    // P0 passes; P1 casts Root Snare.
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &ROOT_SNARE, vec![], Payment::tap(&forests)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
}

#[test]
fn rootwalla_pumps_only_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOTWALLA])
        .mana(P0, ManaType::Green, 4)
        .build();
    let walla = s.find_on_battlefield(P0, &ROOTWALLA).unwrap();
    let i = ability_index(&s, walla, "+2/+2");
    let s = resolve_top(&activate(&s, P0, walla, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, walla), toughness(&s, walla)), (4, 4));
    assert!(activate(&s, P0, walla, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn rowen_draws_when_the_first_draw_is_a_basic_land() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[ROWEN])
        .library(P0, &[FOREST, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert_eq!(s.stack.len(), 1, "revealed a basic land card");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.stack.is_empty(), "the second draw isn't revealed");

    // A nonland first draw: no trigger.
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[ROWEN])
        .library(P0, &[BEAR_CUB, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw);
    assert!(s.stack.is_empty());
}

#[test]
fn run_afoul_makes_the_opponent_sacrifice_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[RUN_AFOUL])
        .battlefield(P1, &[SERRA_ANGEL, CRAW_WURM])
        .mana(P0, ManaType::Green, 1)
        .build();
    // The only flyer goes without a choice.
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUN_AFOUL,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P1, &CRAW_WURM).is_some());
}

#[test]
fn runic_armasaur_draws_when_an_opponent_activates_a_nonmana_ability() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[RUNIC_ARMASAUR])
        .battlefield(P1, &[RIVER_BOA, LLANOWAR_ELVES])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Green, 1)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    // A mana ability doesn't trigger it.
    let t = act(&s, GameAction::activate(P1, elves, 0).build());
    assert!(t.stack.is_empty());
    let boa = s.find_on_battlefield(P1, &RIVER_BOA).unwrap();
    let i = ability_index(&s, boa, "Regenerate");
    let s = activate(&s, P1, boa, i, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn sabertooth_mauler_grows_and_untaps_if_a_creature_died() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield_tapped(P0, &[SABERTOOTH_MAULER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mauler = s.find_on_battlefield(P0, &SABERTOOTH_MAULER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, mauler), 1);
    assert!(!s.object(mauler).unwrap().tapped);
}

#[test]
fn sabertooth_mauler_doesnt_trigger_if_nothing_died() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[SABERTOOTH_MAULER])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
}

#[test]
fn sanctum_of_fruitful_harvest_adds_mana_per_shrine_in_the_first_main_phase() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Draw)
        .battlefield(P0, &[SANCTUM_OF_FRUITFUL_HARVEST, SANCTUM_OF_ALL])
        .unknown_library(P0, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.stack.len(), 1);
    // X = 2 (two Shrines), one color chosen as it resolves.
    let s = option(&resolve_top(&s), P0, 4);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn sandstorm_deals_one_damage_to_each_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[SANDSTORM])
        .battlefield(P0, &[SAVANNAH_LIONS, CRAW_WURM, BEAR_CUB])
        .battlefield(P1, &[FOREST])
        .build();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = attack(&s, P0, &[lions, wurm], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &SANDSTORM, vec![], Payment::tap(&[forest])));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 1);
    assert_eq!(s.object(cub).unwrap().damage, 0);
}

#[test]
fn satyr_wayfinder_takes_a_land_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[SATYR_WAYFINDER])
        .library(
            P0,
            &[BEAR_CUB, FOREST, SERRA_ANGEL, MOUNTAIN, SAVANNAH_LIONS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_creature(&s, &SATYR_WAYFINDER));
    assert_eq!(card_candidates(&s).len(), 2);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    for card in [BEAR_CUB, SERRA_ANGEL, MOUNTAIN] {
        assert!(s.find_in_graveyard(P0, &card).is_some(), "{card}");
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

fn is_creature(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id).unwrap().has_type(CardType::Creature)
}

#[test]
fn natural_affinity_animates_every_land_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_AFFINITY])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_AFFINITY,
        vec![],
        Payment::from_pool(),
    ));
    for land in [forest, island] {
        assert!(is_creature(&s, land));
        assert!(s.characteristics(land).unwrap().has_type(CardType::Land));
        assert_eq!((power(&s, land), toughness(&s, land)), (2, 2));
    }
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(!is_creature(&s, forest));
}

#[test]
fn natural_end_and_naturalize_destroy_an_artifact_or_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_END, NATURALIZE])
        .battlefield(P1, &[GLORIOUS_ANTHEM, ORNITHOPTER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_END,
        vec![Target::Object(anthem)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &GLORIOUS_ANTHEM).is_some());
    assert_eq!(s.player(P0).life, 23);
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURALIZE,
        vec![Target::Object(thopter)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert_eq!(s.player(P0).life, 23);
}

#[test]
fn natural_selection_reorders_a_players_top_three() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_SELECTION])
        .library(P1, &[FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_SELECTION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => {
            assert_eq!(*player, P0);
            cards.clone()
        }
        other => panic!("expected an order-cards decision, got {other:?}"),
    };
    assert_eq!(cards.len(), 3);
    let swamp = find_in_library(&s, P1, &SWAMP).unwrap();
    let mut order = vec![swamp];
    order.extend(cards.iter().copied().filter(|c| *c != swamp));
    let s = choose(&s, P0, order);
    // Don't have them shuffle.
    let s = option(&s, P0, 0);
    let library = &s.player(P1).library;
    assert_eq!(library[0], swamp);
    assert_eq!(s.object(library[3]).unwrap().card.name, "Mountain");
}

#[test]
fn natural_spring_gives_target_player_eight_life() {
    let s = Scenario::new()
        .hand(P0, &[NATURAL_SPRING])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_SPRING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 28);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn natures_lore_puts_a_forest_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_LORE])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &NATURES_LORE, vec![], Payment::from_pool()));
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn natures_resurgence_draws_for_creature_cards_in_each_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_RESURGENCE])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, FOREST])
        .graveyard(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURES_RESURGENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P1).hand.len(), 1);
}

#[test]
fn natures_revolt_makes_every_land_a_two_two() {
    let s = Scenario::new()
        .battlefield(P0, &[NATURES_REVOLT, FOREST])
        .battlefield(P1, &[ISLAND])
        .build();
    for land in [
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P1, &ISLAND).unwrap(),
    ] {
        assert!(is_creature(&s, land));
        assert!(s.characteristics(land).unwrap().has_type(CardType::Land));
        assert_eq!((power(&s, land), toughness(&s, land)), (2, 2));
    }
}

#[test]
fn natures_spiral_returns_a_permanent_card() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_SPIRAL])
        .graveyard(P0, &[BEAR_CUB, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &NATURES_SPIRAL,
            vec![Target::Object(shock)],
            Payment::from_pool()
        )
        .is_err()
    );
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURES_SPIRAL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn needle_storm_hits_only_flyers() {
    let s = Scenario::new()
        .hand(P0, &[NEEDLE_STORM])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[ORNITHOPTER, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &NEEDLE_STORM, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn netcaster_spider_grows_blocking_a_flyer() {
    for attacker_card in [SERRA_ANGEL, BEAR_CUB] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[NETCASTER_SPIDER])
            .battlefield(P1, std::slice::from_ref(&attacker_card))
            .build();
        let spider = s.find_on_battlefield(P0, &NETCASTER_SPIDER).unwrap();
        let attacker = s.find_on_battlefield(P1, &attacker_card).unwrap();
        assert!(s.has_keyword(spider, Keyword::Reach));
        let s = to_blockers(&attack(&s, P1, &[attacker], P0));
        let s = block(&s, P0, spider, attacker);
        let flyer = attacker_card == SERRA_ANGEL;
        assert_eq!(s.stack.len(), usize::from(flyer));
        let s = if flyer { resolve_top(&s) } else { s };
        let expected = if flyer { 4 } else { 2 };
        assert_eq!(power(&s, spider), expected);
        assert_eq!(toughness(&s, spider), 3);
    }
}

#[test]
fn nightpack_ambusher_pumps_wolves_and_makes_one_if_no_spell_was_cast() {
    for cast_spell in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[NIGHTPACK_AMBUSHER])
            .mana(P0, ManaType::Red, 1)
            .unknown_library(P0, 3)
            .unknown_library(P1, 3)
            .build();
        let ambusher = s.find_on_battlefield(P0, &NIGHTPACK_AMBUSHER).unwrap();
        assert!(s.has_keyword(ambusher, Keyword::Flash));
        // It doesn't pump itself.
        assert_eq!(power(&s, ambusher), 4);
        let s = if cast_spell {
            resolve_top(&cast(
                &s,
                P0,
                &SHOCK,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            ))
        } else {
            s
        };
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        assert_eq!(s.stack.len(), usize::from(!cast_spell));
        let s = resolve_top(&s);
        let wolves: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Wolf Token")
            .map(|o| o.id)
            .collect();
        assert_eq!(wolves.len(), usize::from(!cast_spell));
        for wolf in wolves {
            assert_eq!((power(&s, wolf), toughness(&s, wolf)), (3, 3));
        }
    }
}

#[test]
fn nissas_expedition_puts_two_basic_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_EXPEDITION])
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NISSAS_EXPEDITION,
        vec![],
        Payment::from_pool(),
    ));
    let lands = card_candidates(&s);
    assert_eq!(lands.len(), 2);
    let s = choose(&s, P0, lands);
    for land in [FOREST, ISLAND] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
}

#[test]
fn nissas_pilgrimage_finds_two_forests_or_three_with_spell_mastery() {
    for mastery in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[NISSAS_PILGRIMAGE])
            .library(P0, &[FOREST, ISLAND, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::Green, 3);
        if mastery {
            sc = sc.graveyard(P0, &[SHOCK, LIGHTNING_BOLT]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &NISSAS_PILGRIMAGE,
            vec![],
            Payment::from_pool(),
        ));
        let max = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { max, .. },
                ..
            }) => *max,
            other => panic!("expected a card choice, got {other:?}"),
        };
        let found = if mastery { 3 } else { 2 };
        assert_eq!(max, found);
        let forests: Vec<ObjectId> = card_candidates(&s).into_iter().take(found).collect();
        let s = choose(&s, P0, forests.clone());
        let s = choose(&s, P0, vec![forests[0]]);
        let on_battlefield = s.find_all_on_battlefield(P0, &FOREST);
        assert_eq!(on_battlefield.len(), 1);
        assert!(s.object(on_battlefield[0]).unwrap().tapped);
        assert_eq!(s.player(P0).hand.len(), found - 1);
        assert_eq!(s.player(P0).library.len(), 5 - found);
    }
}

#[test]
fn nissas_revelation_draws_power_and_gains_toughness() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_REVELATION])
        .library(P0, &[GRAY_OGRE, FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NISSAS_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    // Gray Ogre is a 2/2.
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(s.find_in_hand(P0, &GRAY_OGRE).is_some());
    assert_eq!(s.player(P0).life, 22);
}

#[test]
fn nissas_revelation_does_nothing_more_for_a_noncreature() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_REVELATION])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NISSAS_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn nissa_vastwood_seer_may_fetch_a_basic_forest() {
    let s = Scenario::new()
        .hand(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast_creature(&s, &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST));
    let s = option(&s, P0, 1);
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn nissa_vastwood_seer_transforms_on_the_seventh_land() {
    for lands in [5, 6] {
        let s = Scenario::new()
            .battlefield(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
            .battlefield(P0, &vec![FOREST; lands])
            .hand(P0, &[FOREST])
            .build();
        let s = play_land(&s, P0, &FOREST);
        let transforms = lands == 6;
        assert_eq!(s.stack.len(), usize::from(transforms));
        let s = if transforms { resolve_top(&s) } else { s };
        let nissa = s
            .find_on_battlefield(P0, &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST)
            .unwrap();
        if transforms {
            assert_eq!(face_name(&s, nissa), "Nissa, Sage Animist");
            assert_eq!(loyalty_of(&s, &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST), 3);
        } else {
            assert_eq!(face_name(&s, nissa), "Nissa, Vastwood Seer");
        }
    }
}

#[test]
fn nissa_sage_animist_reveals_a_land_onto_the_battlefield_or_a_card_to_hand() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let s = resolve_top(&walker_ability(
        &s,
        &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
        "+1:",
        vec![],
    ));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(loyalty_of(&s, &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST), 4);

    let s = Scenario::new()
        .battlefield_transformed(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let s = resolve_top(&walker_ability(
        &s,
        &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
        "+1:",
        vec![],
    ));
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
}

#[test]
fn nissa_sage_animist_makes_ashaya() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
        .build();
    let s = resolve_top(&walker_ability(
        &s,
        &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
        "−2:",
        vec![],
    ));
    let ashaya = s
        .permanents()
        .find(|o| o.card.name == "Ashaya, the Awoken World")
        .unwrap()
        .id;
    assert_eq!((power(&s, ashaya), toughness(&s, ashaya)), (4, 4));
    assert_eq!(loyalty_of(&s, &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST), 1);
}

#[test]
fn nissa_sage_animist_untaps_and_animates_up_to_six_lands() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST])
        .counters(
            P0,
            &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
            CounterKind::Loyalty,
            4,
        )
        .battlefield_tapped(P0, &[FOREST, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&walker_ability(
        &s,
        &NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
        "−7:",
        forests.iter().map(|f| Target::Object(*f)).collect(),
    ));
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    for forest in forests {
        assert!(!s.object(forest).unwrap().tapped);
        assert!(is_creature(&s, forest));
        assert!(s.characteristics(forest).unwrap().has_subtype("Elemental"));
        assert_eq!((power(&s, forest), toughness(&s, forest)), (6, 6));
    }
}

#[test]
fn nissa_worldwaker_animates_a_land_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WORLDWAKER, FOREST])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(
        &s,
        s.find_on_battlefield(P0, &NISSA_WORLDWAKER).unwrap(),
        "Target land",
    );
    let nissa = s.find_on_battlefield(P0, &NISSA_WORLDWAKER).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(is_creature(&s, forest));
    assert!(s.has_keyword(forest, Keyword::Trample));
    assert!(s.characteristics(forest).unwrap().has_subtype("Elemental"));
    assert_eq!((power(&s, forest), toughness(&s, forest)), (4, 4));
    assert_eq!(loyalty_of(&s, &NISSA_WORLDWAKER), 4);
}

#[test]
fn nissa_worldwaker_untaps_up_to_four_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WORLDWAKER])
        .battlefield_tapped(P0, &[FOREST, FOREST, ISLAND])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_WORLDWAKER).unwrap();
    let i = ability_index(&s, nissa, "Untap up to four");
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(
        activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(island)],
            Payment::default()
        )
        .is_err()
    );
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(
        &activate(
            &s,
            P0,
            nissa,
            i,
            forests.iter().map(|f| Target::Object(*f)).collect(),
            Payment::default(),
        )
        .unwrap(),
    );
    for forest in forests {
        assert!(!s.object(forest).unwrap().tapped);
    }
}

#[test]
fn nissa_worldwaker_ultimate_fetches_elemental_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_WORLDWAKER])
        .counters(P0, &NISSA_WORLDWAKER, CounterKind::Loyalty, 4)
        .library(P0, &[FOREST, SERRA_ANGEL, ISLAND, FOREST])
        .build();
    let s = walker_ability(&s, &NISSA_WORLDWAKER, "−7:", vec![]);
    let s = resolve_top(&s);
    let lands = card_candidates(&s);
    assert_eq!(lands.len(), 3);
    let s = choose(&s, P0, lands);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name != "Nissa, Worldwaker")
        .map(|o| o.id)
        .collect();
    assert_eq!(lands.len(), 3);
    for land in lands {
        assert!(is_creature(&s, land));
        assert!(s.has_keyword(land, Keyword::Trample));
        assert_eq!((power(&s, land), toughness(&s, land)), (4, 4));
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn vanilla_norwood_ranger_and_order_of_the_sacred_bell() {
    let s = Scenario::new()
        .battlefield(P0, &[NORWOOD_RANGER, ORDER_OF_THE_SACRED_BELL])
        .build();
    let ranger = s.find_on_battlefield(P0, &NORWOOD_RANGER).unwrap();
    assert_eq!((power(&s, ranger), toughness(&s, ranger)), (1, 2));
    let monk = s
        .find_on_battlefield(P0, &ORDER_OF_THE_SACRED_BELL)
        .unwrap();
    assert_eq!((power(&s, monk), toughness(&s, monk)), (4, 3));
}

#[test]
fn oakenform_gives_plus_three_plus_three() {
    let s = Scenario::new()
        .hand(P0, &[OAKENFORM])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OAKENFORM,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (5, 5));
}

#[test]
fn oath_of_the_ancient_wood_counters_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_THE_ANCIENT_WOOD])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OATH_OF_THE_ANCIENT_WOOD,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(plus_counters(&s, cub), 1);
}

#[test]
fn oath_of_the_ancient_wood_may_counter_when_another_enchantment_enters() {
    for accept in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[GLORIOUS_ANTHEM])
            .battlefield(P0, &[OATH_OF_THE_ANCIENT_WOOD, BEAR_CUB])
            .mana(P0, ManaType::White, 3)
            .build();
        let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &GLORIOUS_ANTHEM,
            vec![],
            Payment::from_pool(),
        ));
        let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
        let s = resolve_top(&s);
        let s = option(&s, P0, usize::from(accept));
        assert_eq!(plus_counters(&s, cub), u32::from(accept));
    }
}

#[test]
fn obstinate_baloth_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[OBSTINATE_BALOTH])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_creature(&s, &OBSTINATE_BALOTH));
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn obstinate_baloth_enters_when_an_opponent_makes_you_discard_it() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[OBSTINATE_BALOTH, FOREST])
        .hand(P1, &[MIND_ROT])
        .mana(P1, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &MIND_ROT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &OBSTINATE_BALOTH).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
}

#[test]
fn obstinate_baloth_discarded_by_yourself_goes_to_the_graveyard() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[OBSTINATE_BALOTH])
        .build();
    let baloth = s.find_in_hand(P0, &OBSTINATE_BALOTH).unwrap();
    let s = discard_for_life(&s, baloth);
    assert!(s.find_in_graveyard(P0, &OBSTINATE_BALOTH).is_some());
}

#[test]
fn orchard_spirit_is_blocked_only_by_flying_or_reach() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ORCHARD_SPIRIT])
        .battlefield(P1, &[BEAR_CUB, GIANT_SPIDER, SERRA_ANGEL])
        .build();
    let spirit = s.find_on_battlefield(P0, &ORCHARD_SPIRIT).unwrap();
    let s = to_blockers(&attack(&s, P0, &[spirit], P1));
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let blocks_with = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: spirit,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!blocks_with(cub));
    assert!(blocks_with(
        s.find_on_battlefield(P1, &GIANT_SPIDER).unwrap()
    ));
    assert!(blocks_with(
        s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap()
    ));
}

#[test]
fn ornery_dilophosaur_grows_if_you_control_a_big_creature() {
    for big in [false, true] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[ORNERY_DILOPHOSAUR]);
        if big {
            sc = sc.battlefield(P0, &[CRAW_WURM]);
        }
        let s = sc.build();
        let dino = s.find_on_battlefield(P0, &ORNERY_DILOPHOSAUR).unwrap();
        assert!(s.has_keyword(dino, Keyword::Deathtouch));
        let s = attack(&s, P0, &[dino], P1);
        assert_eq!(s.stack.len(), usize::from(big));
        let s = if big { resolve_top(&s) } else { s };
        let expected = if big { 4 } else { 2 };
        assert_eq!((power(&s, dino), toughness(&s, dino)), (expected, expected));
    }
}

#[test]
fn overcome_pumps_the_team_and_gives_trample() {
    let s = Scenario::new()
        .hand(P0, &[OVERCOME])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &OVERCOME, vec![], Payment::from_pool()));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(power(&s, lions), 2);
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

#[test]
fn overgrowth_adds_two_green_when_its_land_is_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &OVERGROWTH, P0, &FOREST)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert!(s.stack.is_empty());
}

#[test]
fn overgrowth_elemental_counters_another_elemental_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[OVERGROWTH_ELEMENTAL])
        .battlefield(P0, &[PRIMEVAL_FORCE, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let force = s.find_on_battlefield(P0, &PRIMEVAL_FORCE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = cast_creature(&s, &OVERGROWTH_ELEMENTAL);
    let elemental = s.find_on_battlefield(P0, &OVERGROWTH_ELEMENTAL).unwrap();
    // Not a non-Elemental, nor itself.
    for wrong in [cub, elemental] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(wrong)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(force)]));
    assert_eq!(plus_counters(&s, force), 1);
}

#[test]
fn overgrowth_elemental_gains_life_and_grows_when_another_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .battlefield(P0, &[OVERGROWTH_ELEMENTAL, BEAR_CUB, PHYTOTITAN])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 3)
        .build();
    let elemental = s.find_on_battlefield(P0, &OVERGROWTH_ELEMENTAL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let titan = s.find_on_battlefield(P0, &PHYTOTITAN).unwrap();
    // A non-Elemental: 1 life, no counter.
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(plus_counters(&s, elemental), 0);
    // An Elemental (Phytotitan's own trigger goes on the stack too).
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(titan)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(plus_counters(&s, elemental), 1);
}

#[test]
fn overwhelm_gives_plus_three_plus_three() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELM])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 7)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &OVERWHELM, vec![], Payment::from_pool()));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (5, 5));
}

#[test]
fn overwhelming_stampede_pumps_by_the_greatest_power() {
    let s = Scenario::new()
        .hand(P0, &[OVERWHELMING_STAMPEDE])
        .battlefield(P0, &[BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OVERWHELMING_STAMPEDE,
        vec![],
        Payment::from_pool(),
    ));
    // Craw Wurm is a 6/4: X is 6, fixed as it resolves.
    assert_eq!((power(&s, cub), toughness(&s, cub)), (8, 8));
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (12, 10));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.has_keyword(wurm, Keyword::Trample));
}

#[test]
fn vanilla_panther_warriors_and_keyword_pincher_beetles_and_primal_huntbeast() {
    let s = Scenario::new()
        .battlefield(P0, &[PANTHER_WARRIORS, PINCHER_BEETLES, PRIMAL_HUNTBEAST])
        .build();
    let panther = s.find_on_battlefield(P0, &PANTHER_WARRIORS).unwrap();
    assert_eq!((power(&s, panther), toughness(&s, panther)), (6, 3));
    let beetles = s.find_on_battlefield(P0, &PINCHER_BEETLES).unwrap();
    assert!(s.has_keyword(beetles, Keyword::Shroud));
    let beast = s.find_on_battlefield(P0, &PRIMAL_HUNTBEAST).unwrap();
    assert!(s.has_keyword(beast, Keyword::Hexproof));
}

#[test]
fn paragon_of_eternal_wilds_pumps_other_green_creatures_and_grants_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[PARAGON_OF_ETERNAL_WILDS, BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let paragon = s
        .find_on_battlefield(P0, &PARAGON_OF_ETERNAL_WILDS)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(power(&s, paragon), 2);
    assert_eq!(power(&s, cub), 3);
    assert_eq!(power(&s, lions), 2);
    let i = ability_index(&s, paragon, "gains trample");
    for wrong in [paragon, lions] {
        assert!(
            activate(
                &s,
                P0,
                paragon,
                i,
                vec![Target::Object(wrong)],
                Payment::from_pool()
            )
            .is_err()
        );
    }
    let s = resolve_top(
        &activate(
            &s,
            P0,
            paragon,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(s.object(paragon).unwrap().tapped);
}

#[test]
fn phytotitan_returns_tapped_at_its_owners_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[PHYTOTITAN])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let titan = s.find_on_battlefield(P0, &PHYTOTITAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(titan)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &PHYTOTITAN).is_some());
    // Not at the opponent's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert!(s.find_in_graveyard(P0, &PHYTOTITAN).is_some());
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    let titan = s.find_on_battlefield(P0, &PHYTOTITAN).unwrap();
    assert!(s.object(titan).unwrap().tapped);
    assert_eq!(s.object(titan).unwrap().controller, P0);
}

#[test]
fn phytotitan_exiled_from_the_graveyard_stays_exiled() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[PHYTOTITAN, SCAVENGING_OOZE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let titan = s.find_on_battlefield(P0, &PHYTOTITAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(titan)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let card = s.find_in_graveyard(P0, &PHYTOTITAN).unwrap();
    let ooze = s.find_on_battlefield(P0, &SCAVENGING_OOZE).unwrap();
    let i = ability_index(&s, ooze, "Exile target card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ooze,
            i,
            vec![Target::Object(card)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(s.find_on_battlefield(P0, &PHYTOTITAN).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Phytotitan")
    );
}

#[test]
fn plow_under_puts_two_lands_on_top_in_their_owners_order() {
    let s = Scenario::new()
        .hand(P0, &[PLOW_UNDER])
        .battlefield(P1, &[FOREST, ISLAND])
        .library(P1, &[SWAMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLOW_UNDER,
        vec![Target::Object(forest), Target::Object(island)],
        Payment::from_pool(),
    ));
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => {
            assert_eq!(*player, P1, "rule 401.4: the owner orders them");
            cards.clone()
        }
        other => panic!("expected an order-cards decision, got {other:?}"),
    };
    let island_card = cards
        .iter()
        .copied()
        .find(|c| s.object(*c).unwrap().card.name == "Island")
        .unwrap();
    let mut order = vec![island_card];
    order.extend(cards.iter().copied().filter(|c| *c != island_card));
    let s = choose(&s, P1, order);
    let library: Vec<String> = s
        .player(P1)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library, vec!["Island", "Forest", "Swamp"]);
}

#[test]
fn plummet_destroys_only_a_flyer() {
    let s = Scenario::new()
        .hand(P0, &[PLUMMET])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PLUMMET,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLUMMET,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn portcullis_vine_sacrifices_a_defender_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[PORTCULLIS_VINE, WALL_OF_STONE, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let vine = s.find_on_battlefield(P0, &PORTCULLIS_VINE).unwrap();
    assert!(s.has_keyword(vine, Keyword::Defender));
    let i = ability_index(&s, vine, "Draw a card");
    let with_sacrifice = |victim| Payment {
        additional: vec![AdditionalCost::Sacrifice(victim)],
        ..Payment::default()
    };
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(activate(&s, P0, vine, i, vec![], with_sacrifice(cub)).is_err());
    let wall = s.find_on_battlefield(P0, &WALL_OF_STONE).unwrap();
    let s = resolve_top(&activate(&s, P0, vine, i, vec![], with_sacrifice(wall)).unwrap());
    assert!(s.find_in_graveyard(P0, &WALL_OF_STONE).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn pradesh_gypsies_shrinks_a_creatures_power() {
    let s = Scenario::new()
        .battlefield(P0, &[PRADESH_GYPSIES])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let gypsies = s.find_on_battlefield(P0, &PRADESH_GYPSIES).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let i = ability_index(&s, gypsies, "-2/-0");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            gypsies,
            i,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (4, 4));
    assert!(s.object(gypsies).unwrap().tapped);
}

#[test]
fn predatory_sliver_pumps_slivers_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[PREDATORY_SLIVER, PREDATORY_SLIVER, BEAR_CUB])
        .battlefield(P1, &[PREDATORY_SLIVER])
        .build();
    for sliver in s.find_all_on_battlefield(P0, &PREDATORY_SLIVER) {
        assert_eq!((power(&s, sliver), toughness(&s, sliver)), (3, 3));
    }
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(power(&s, cub), 2);
    let theirs = s.find_on_battlefield(P1, &PREDATORY_SLIVER).unwrap();
    assert_eq!(power(&s, theirs), 2);
}

#[test]
fn predatory_wurm_grows_with_a_garruk() {
    for garruk in [false, true] {
        let mut sc = Scenario::new().battlefield(P0, &[PREDATORY_WURM]);
        if garruk {
            sc = sc.battlefield(P0, &[GARRUK_WILDSPEAKER]);
        }
        let s = sc.build();
        let wurm = s.find_on_battlefield(P0, &PREDATORY_WURM).unwrap();
        assert!(s.has_keyword(wurm, Keyword::Vigilance));
        let expected = if garruk { 6 } else { 4 };
        assert_eq!((power(&s, wurm), toughness(&s, wurm)), (expected, expected));
    }
}

#[test]
fn prey_upon_makes_two_creatures_fight() {
    let s = Scenario::new()
        .hand(P0, &[PREY_UPON])
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PREY_UPON,
        vec![Target::Object(wurm), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
}

#[test]
fn pridemalkin_counters_a_creature_which_then_has_trample() {
    let s = Scenario::new()
        .hand(P0, &[PRIDEMALKIN])
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = cast_creature(&s, &PRIDEMALKIN);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(plus_counters(&s, cub), 1);
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
    let malkin = s.find_on_battlefield(P0, &PRIDEMALKIN).unwrap();
    assert!(!s.has_keyword(malkin, Keyword::Trample));
}

#[test]
fn primal_cocoon_grows_its_creature_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PRIMAL_COCOON, P0, &BEAR_CUB)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Not on the opponent's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Draw
    });
    assert_eq!(plus_counters(&s, cub), 0);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, cub), 1);
}

#[test]
fn primal_cocoon_is_sacrificed_when_its_creature_attacks_or_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PRIMAL_COCOON, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&attack(&s, P0, &[cub], P1));
    assert!(s.find_in_graveyard(P0, &PRIMAL_COCOON).is_some());

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &PRIMAL_COCOON, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = to_blockers(&attack(&s, P1, &[lions], P0));
    let s = resolve_top(&block(&s, P0, cub, lions));
    assert!(s.find_in_graveyard(P0, &PRIMAL_COCOON).is_some());
}

#[test]
fn primal_order_punishes_each_player_for_nonbasic_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_ORDER, FOREST, LLANOWAR_WASTES])
        .battlefield(P1, &[KARPLUSAN_FOREST, LLANOWAR_WASTES, ISLAND])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 20);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 19);
    assert_eq!(s.player(P1).life, 18);
}

#[test]
fn primal_rage_gives_your_creatures_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_RAGE, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert!(!s.has_keyword(lions, Keyword::Trample));
}

#[test]
fn primeval_force_stays_only_if_three_forests_are_sacrificed() {
    let start = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[PRIMEVAL_FORCE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &start,
        P0,
        &PRIMEVAL_FORCE,
        vec![],
        Payment::from_pool(),
    )));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let paid = choose(&s, P0, forests);
    assert!(paid.find_on_battlefield(P0, &PRIMEVAL_FORCE).is_some());
    assert!(paid.find_on_battlefield(P0, &FOREST).is_none());
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &PRIMEVAL_FORCE).is_some());
    assert_eq!(declined.find_all_on_battlefield(P0, &FOREST).len(), 3);
}

#[test]
fn scapeshift_trades_sacrificed_lands_for_as_many_from_the_library() {
    let s = Scenario::new()
        .hand(P0, &[SCAPESHIFT])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .library(P0, &[ISLAND, SWAMP, PLAINS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_top(&cast(&s, P0, &SCAPESHIFT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, forests);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    // Scapeshift itself is still on the stack.
    assert_eq!(s.player(P0).graveyard.len(), 2);
    // Up to two land cards, not three and not the creature.
    assert_eq!(card_candidates(&s).len(), 3);
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island, swamp, plains]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![island, swamp]);
    for land in [ISLAND, SWAMP] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(s.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn scavenger_folk_destroys_target_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[SCAVENGER_FOLK])
        .battlefield(P1, &[SOL_RING])
        .mana(P0, ManaType::Green, 1)
        .build();
    let folk = s.find_on_battlefield(P0, &SCAVENGER_FOLK).unwrap();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let i = ability_index(&s, folk, "Destroy target artifact");
    let s = activate(
        &s,
        P0,
        folk,
        i,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &SCAVENGER_FOLK).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

#[test]
fn scion_of_the_wild_counts_creatures_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_THE_WILD, GRIZZLY_BEARS, BEAR_CUB])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let scion = s.find_on_battlefield(P0, &SCION_OF_THE_WILD).unwrap();
    assert_eq!(power(&s, scion), 3);
    assert_eq!(toughness(&s, scion), 3);
}

#[test]
fn scryb_sprites_and_sedge_scorpion_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRYB_SPRITES, SEDGE_SCORPION])
        .build();
    let sprites = s.find_on_battlefield(P0, &SCRYB_SPRITES).unwrap();
    let scorpion = s.find_on_battlefield(P0, &SEDGE_SCORPION).unwrap();
    assert!(s.has_keyword(sprites, Keyword::Flying));
    assert!(s.has_keyword(scorpion, Keyword::Deathtouch));
}

#[test]
fn season_of_growth_scries_on_creatures_entering_and_draws_on_targeting() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, GIANT_GROWTH])
        .battlefield(P0, &[SEASON_OF_GROWTH])
        .library(P0, &[FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_creature(&s, &GRIZZLY_BEARS);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.player(P0).library.last(), Some(&forest));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

#[test]
fn season_of_growth_ignores_spells_targeting_opponents_creatures() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[SEASON_OF_GROWTH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn seedborn_muse_untaps_your_permanents_in_the_opponents_untap_step() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[SEEDBORN_MUSE])
        .battlefield_tapped(P0, &[FOREST, GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[MOUNTAIN])
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(!s.object(mountain).unwrap().tapped);
}

#[test]
fn seeker_of_skybreak_untaps_target_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SEEKER_OF_SKYBREAK])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .build();
    let seeker = s.find_on_battlefield(P0, &SEEKER_OF_SKYBREAK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, seeker, "Untap target creature");
    let s = activate(
        &s,
        P0,
        seeker,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(seeker).unwrap().tapped);
}

#[test]
fn sentinel_and_skysnare_spiders_have_reach_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SENTINEL_SPIDER, SKYSNARE_SPIDER])
        .build();
    for card in [SENTINEL_SPIDER, SKYSNARE_SPIDER] {
        let id = s.find_on_battlefield(P0, &card).unwrap();
        assert!(s.has_keyword(id, Keyword::Reach));
        assert!(s.has_keyword(id, Keyword::Vigilance));
    }
}

#[test]
fn serpents_gift_grants_deathtouch_until_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[SERPENTS_GIFT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SERPENTS_GIFT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
}

#[test]
fn setessan_training_draws_and_grants_power_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[SETESSAN_TRAINING])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    // Enchant creature you control.
    assert!(
        try_cast(
            &s,
            P0,
            &SETESSAN_TRAINING,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SETESSAN_TRAINING,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(power(&s, bears), 3);
    assert_eq!(toughness(&s, bears), 2);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn shaman_of_spring_draws_a_card_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[SHAMAN_OF_SPRING])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_creature(&s, &SHAMAN_OF_SPRING));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn shanodin_dryads_has_forestwalk() {
    let s = Scenario::new().battlefield(P0, &[SHANODIN_DRYADS]).build();
    let dryads = s.find_on_battlefield(P0, &SHANODIN_DRYADS).unwrap();
    assert!(s.has_keyword(dryads, Keyword::Forestwalk));
}

#[test]
fn shared_summons_fetches_two_creatures_with_different_names() {
    let s = Scenario::new()
        .hand(P0, &[SHARED_SUMMONS])
        .library(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &SHARED_SUMMONS, vec![], Payment::from_pool()));
    let bears = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS))
        .collect::<Vec<_>>();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: bears
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bear = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![bear, cub]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn shifting_ceratops_cant_be_countered() {
    let s = Scenario::new()
        .hand(P0, &[SHIFTING_CERATOPS])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Green, 4)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &SHIFTING_CERATOPS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &SHIFTING_CERATOPS).is_some());
}

#[test]
fn shifting_ceratops_gains_the_chosen_keyword() {
    let s = Scenario::new()
        .battlefield(P0, &[SHIFTING_CERATOPS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let ceratops = s.find_on_battlefield(P0, &SHIFTING_CERATOPS).unwrap();
    let i = ability_index(&s, ceratops, "your choice of reach");
    let s = activate(&s, P0, ceratops, i, vec![], Payment::from_pool()).unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.has_keyword(ceratops, Keyword::Trample));
    assert!(!s.has_keyword(ceratops, Keyword::Reach));
    assert!(!s.has_keyword(ceratops, Keyword::Haste));
}

#[test]
fn shifting_ceratops_has_protection_from_blue() {
    let s = Scenario::new()
        .hand(P1, &[UNSUMMON])
        .battlefield(P0, &[SHIFTING_CERATOPS])
        .mana(P1, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let ceratops = s.find_on_battlefield(P0, &SHIFTING_CERATOPS).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(ceratops)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn shrink_gives_minus_five_power() {
    let s = Scenario::new()
        .hand(P0, &[SHRINK])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHRINK,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(power(&s, angel), -1);
    assert_eq!(toughness(&s, angel), 4);
}

#[test]
fn silklash_spider_deals_x_damage_to_each_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[SILKLASH_SPIDER, SCRYB_SPRITES])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let spider = s.find_on_battlefield(P0, &SILKLASH_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, spider, "each creature with flying");
    let s = activate_x(&s, P0, spider, i, vec![], Payment::from_pool(), 2).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(bears).unwrap().damage, 0);
    assert_eq!(s.object(spider).unwrap().damage, 0);
    assert!(s.find_in_graveyard(P0, &SCRYB_SPRITES).is_some());
}

#[test]
fn silverback_ape_is_a_vanilla_five_five() {
    let s = Scenario::new().battlefield(P0, &[SILVERBACK_APE]).build();
    let ape = s.find_on_battlefield(P0, &SILVERBACK_APE).unwrap();
    assert_eq!((power(&s, ape), toughness(&s, ape)), (5, 5));
}

#[test]
fn silverback_shaman_draws_when_it_dies() {
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[SILVERBACK_SHAMAN])
        .library(P0, &[FOREST])
        .mana(P1, ManaType::Red, 2)
        .active_player(P1)
        .build();
    let shaman = s.find_on_battlefield(P0, &SILVERBACK_SHAMAN).unwrap();
    assert!(s.has_keyword(shaman, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(shaman)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(shaman)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SILVERBACK_SHAMAN).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn skalla_wolf_takes_a_green_card_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[SKALLA_WOLF])
        .library(
            P0,
            &[
                FOREST,
                SERRA_ANGEL,
                GRIZZLY_BEARS,
                MOUNTAIN,
                GIANT_GROWTH,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_creature(&s, &SKALLA_WOLF));
    // Bear Cub is sixth: only the top five are looked at.
    assert_eq!(card_candidates(&s).len(), 2);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&BEAR_CUB)
    );
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn skyshroud_ranger_puts_a_land_from_hand_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[FOREST, GRIZZLY_BEARS])
        .battlefield(P0, &[SKYSHROUD_RANGER])
        .build();
    let ranger = s.find_on_battlefield(P0, &SKYSHROUD_RANGER).unwrap();
    let i = ability_index(&s, ranger, "land card from your hand");
    let s = resolve_top(&activate(&s, P0, ranger, i, vec![], Payment::default()).unwrap());
    assert_eq!(card_candidates(&s).len(), 1);
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    // Putting a land onto the battlefield isn't playing it.
    assert_eq!(s.lands_played_this_turn(P0), 0);
}

#[test]
fn skyshroud_ranger_activates_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::Upkeep)
        .hand(P0, &[FOREST])
        .battlefield(P0, &[SKYSHROUD_RANGER])
        .build();
    let ranger = s.find_on_battlefield(P0, &SKYSHROUD_RANGER).unwrap();
    let i = ability_index(&s, ranger, "land card from your hand");
    assert!(activate(&s, P0, ranger, i, vec![], Payment::default()).is_err());
}

#[test]
fn skyway_sniper_pings_only_fliers() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYWAY_SNIPER])
        .battlefield(P1, &[SCRYB_SPRITES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let sniper = s.find_on_battlefield(P0, &SKYWAY_SNIPER).unwrap();
    assert!(s.has_keyword(sniper, Keyword::Reach));
    let sprites = s.find_on_battlefield(P1, &SCRYB_SPRITES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sniper, "target creature with flying");
    assert!(
        activate(
            &s,
            P0,
            sniper,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        sniper,
        i,
        vec![Target::Object(sprites)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SCRYB_SPRITES).is_some());
}

#[test]
fn snarespinner_gets_two_power_blocking_a_flier() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SNARESPINNER])
        .battlefield(P1, &[SCRYB_SPRITES])
        .build();
    let spinner = s.find_on_battlefield(P0, &SNARESPINNER).unwrap();
    assert!(s.has_keyword(spinner, Keyword::Reach));
    let sprites = s.find_on_battlefield(P1, &SCRYB_SPRITES).unwrap();
    let s = to_blockers(&attack(&s, P1, &[sprites], P0));
    let s = block(&s, P0, spinner, sprites);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, spinner), 3);
    assert_eq!(toughness(&s, spinner), 3);
}

#[test]
fn snarespinner_doesnt_trigger_blocking_a_ground_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SNARESPINNER])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let spinner = s.find_on_battlefield(P0, &SNARESPINNER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P1, &[cub], P0));
    let s = block(&s, P0, spinner, cub);
    assert!(s.stack.is_empty());
}

#[test]
fn somberwald_alpha_pumps_a_creature_you_control_that_becomes_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOMBERWALD_ALPHA, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[bears], P1));
    let s = block(&s, P1, cub, bears);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(power(&s, bears), 3);
    assert_eq!(toughness(&s, bears), 3);
}

#[test]
fn somberwald_alpha_grants_trample_to_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SOMBERWALD_ALPHA, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let alpha = s.find_on_battlefield(P0, &SOMBERWALD_ALPHA).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, alpha, "gains trample");
    assert!(
        activate(
            &s,
            P0,
            alpha,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = activate(
        &s,
        P0,
        alpha,
        i,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Trample));
}

fn beasts(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Beast Token")
        .count()
}

#[test]
fn soul_of_zendikar_makes_beasts_from_the_battlefield_and_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_ZENDIKAR])
        .mana(P0, ManaType::Green, 5)
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_ZENDIKAR).unwrap();
    assert!(s.has_keyword(soul, Keyword::Reach));
    let i = ability_index(&s, soul, "{3}{G}{G}: Create");
    let s = resolve_top(&activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(beasts(&s, P0), 1);

    let s = Scenario::new()
        .graveyard(P0, &[SOUL_OF_ZENDIKAR])
        .mana(P0, ManaType::Green, 5)
        .build();
    let soul = s.find_in_graveyard(P0, &SOUL_OF_ZENDIKAR).unwrap();
    let i = ability_index(&s, soul, "Exile this card from your graveyard");
    let s = activate(&s, P0, soul, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &SOUL_OF_ZENDIKAR).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(beasts(&s, P0), 1);
}

#[test]
fn spiked_baloth_spined_wurm_and_stampeding_rhino_are_what_they_say() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIKED_BALOTH, SPINED_WURM, STAMPEDING_RHINO])
        .build();
    let baloth = s.find_on_battlefield(P0, &SPIKED_BALOTH).unwrap();
    let wurm = s.find_on_battlefield(P0, &SPINED_WURM).unwrap();
    let rhino = s.find_on_battlefield(P0, &STAMPEDING_RHINO).unwrap();
    assert!(s.has_keyword(baloth, Keyword::Trample));
    assert!(s.has_keyword(rhino, Keyword::Trample));
    assert!(!s.has_keyword(wurm, Keyword::Trample));
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (5, 4));
}

#[test]
fn spitting_spider_sacrifices_a_land_to_ping_each_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[SPITTING_SPIDER, FOREST])
        .battlefield(P1, &[SCRYB_SPRITES, SERRA_ANGEL, BEAR_CUB])
        .build();
    let spider = s.find_on_battlefield(P0, &SPITTING_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let i = ability_index(&s, spider, "Sacrifice a land");
    let s = activate(
        &s,
        P0,
        spider,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(forest)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SCRYB_SPRITES).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 1);
    assert_eq!(s.object(cub).unwrap().damage, 0);
}

fn saprolings(s: &GameState, player: PlayerId) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == "Saproling Token")
        .count()
}

#[test]
fn sporemound_makes_a_saproling_on_landfall() {
    let s = Scenario::new()
        .hand(P0, &[FOREST])
        .battlefield(P0, &[SPOREMOUND])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(saprolings(&s, P0), 1);
}

#[test]
fn sporeweb_weaver_gains_life_and_makes_a_saproling_when_dealt_damage() {
    let s = Scenario::new()
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SPOREWEB_WEAVER])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let weaver = s.find_on_battlefield(P0, &SPOREWEB_WEAVER).unwrap();
    assert!(s.has_keyword(weaver, Keyword::Reach));
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(weaver)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
    assert_eq!(saprolings(&s, P0), 1);
}

#[test]
fn sporeweb_weaver_has_hexproof_from_blue() {
    let s = Scenario::new()
        .hand(P1, &[UNSUMMON])
        .hand(P0, &[UNSUMMON])
        .battlefield(P0, &[SPOREWEB_WEAVER])
        .mana(P1, ManaType::Blue, 1)
        .mana(P0, ManaType::Blue, 1)
        .active_player(P1)
        .build();
    let weaver = s.find_on_battlefield(P0, &SPOREWEB_WEAVER).unwrap();
    assert!(
        try_cast(
            &s,
            P1,
            &UNSUMMON,
            vec![Target::Object(weaver)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Its controller may still target it.
    let s = act(&s, GameAction::pass(P1));
    assert!(
        try_cast(
            &s,
            P0,
            &UNSUMMON,
            vec![Target::Object(weaver)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

#[test]
fn spreading_algae_destroys_the_swamp_when_tapped_and_returns_to_hand() {
    let s = Scenario::new()
        .hand(P0, &[SPREADING_ALGAE])
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[SWAMP, MOUNTAIN])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let swamp = s.find_on_battlefield(P1, &SWAMP).unwrap();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    // Enchant Swamp.
    assert!(
        try_cast(
            &s,
            P0,
            &SPREADING_ALGAE,
            vec![Target::Object(mountain)],
            Payment::tap(&[forest])
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPREADING_ALGAE,
        vec![Target::Object(swamp)],
        Payment::tap(&[forest]),
    ));
    assert!(s.find_on_battlefield(P0, &SPREADING_ALGAE).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::activate(P1, swamp, 0).build());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    // The Aura goes to the graveyard and its trigger returns it.
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &SPREADING_ALGAE).is_some());
}

#[test]
fn squall_deals_two_damage_to_each_flier() {
    let s = Scenario::new()
        .hand(P0, &[SQUALL])
        .battlefield(P0, &[SCRYB_SPRITES])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &SQUALL, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &SCRYB_SPRITES).is_some());
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(s.object(cub).unwrap().damage, 0);
}

#[test]
fn stalking_tiger_cant_be_blocked_by_more_than_one_creature() {
    assert!(double_block_refused(STALKING_TIGER));
}

#[test]
fn stampede_pumps_attacking_creatures_and_gives_trample() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[STAMPEDE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, FOREST, FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(&s, P0, &STAMPEDE, vec![], Payment::tap(&forests)));
    assert_eq!(power(&s, bears), 3);
    assert_eq!(toughness(&s, bears), 2);
    assert!(s.has_keyword(bears, Keyword::Trample));
    assert_eq!(power(&s, cub), 2);
    assert!(!s.has_keyword(cub, Keyword::Trample));
}

#[test]
fn stampeding_wildebeests_returns_a_green_creature_each_upkeep() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[STAMPEDING_WILDEBEESTS, GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[FOREST])
        .build();
    let beasts = s.find_on_battlefield(P0, &STAMPEDING_WILDEBEESTS).unwrap();
    assert!(s.has_keyword(beasts, Keyword::Trample));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    // The white Angel isn't a candidate.
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => assert_eq!(candidates.len(), 2),
        other => panic!("expected an object choice, got {other:?}"),
    }
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &STAMPEDING_WILDEBEESTS).is_some());
}

#[test]
fn stingerfling_spider_may_destroy_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[STINGERFLING_SPIDER])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_creature(&s, &STINGERFLING_SPIDER);
    let spider = s.find_on_battlefield(P0, &STINGERFLING_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Reach));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(angel)]);
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn stream_of_life_gives_target_player_x_life() {
    let s = Scenario::new()
        .hand(P0, &[STREAM_OF_LIFE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &STREAM_OF_LIFE,
        vec![Target::Player(P1)],
        4,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 24);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn summer_bloom_allows_three_more_land_plays() {
    let s = Scenario::new()
        .hand(P0, &[SUMMER_BLOOM, FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SUMMER_BLOOM, vec![], Payment::from_pool()));
    let mut s = s;
    for _ in 0..4 {
        s = play_land(&s, P0, &FOREST);
    }
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 4);
    let fifth = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, fifth).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

#[test]
fn sunblade_elf_grows_with_a_plains_and_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[SUNBLADE_ELF, GRIZZLY_BEARS])
        .build();
    let elf = s.find_on_battlefield(P0, &SUNBLADE_ELF).unwrap();
    assert_eq!(power(&s, elf), 1);
    let s = Scenario::new()
        .battlefield(P0, &[SUNBLADE_ELF, GRIZZLY_BEARS, PLAINS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let elf = s.find_on_battlefield(P0, &SUNBLADE_ELF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, elf), toughness(&s, elf)), (2, 2));
    let i = ability_index(&s, elf, "Creatures you control get");
    let s = resolve_top(&activate(&s, P0, elf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, elf), toughness(&s, elf)), (3, 3));
    assert_eq!((power(&s, bears), toughness(&s, bears)), (3, 3));
    assert_eq!(power(&s, cub), 2);
}

#[test]
fn sylvan_basilisk_destroys_each_creature_blocking_it() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SYLVAN_BASILISK])
        .battlefield(P1, &[BEAR_CUB, GRIZZLY_BEARS])
        .build();
    let basilisk = s.find_on_battlefield(P0, &SYLVAN_BASILISK).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = to_blockers(&attack(&s, P0, &[basilisk], P1));
    let s = blocks(&s, &[(cub, basilisk), (bears, basilisk)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

fn object_candidates(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected an object choice, got {other:?}"),
    }
}

#[test]
fn sylvan_library_draws_two_then_pays_life_or_puts_cards_back() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SYLVAN_LIBRARY])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND, SWAMP])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let s = option(&resolve_top(&s), P0, 1);
    // The three cards drawn this turn, not the Bears.
    assert_eq!(object_candidates(&s).len(), 3);
    let mountain = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![mountain]);
    let s = pay(&s, P0, Some(Payment::default()));
    assert_eq!(s.player(P0).life, 16);
    // The Mountain kept isn't chosen again.
    assert_eq!(object_candidates(&s).len(), 2);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    let s = pay(&s, P0, None);
    assert_eq!(s.player(P0).life, 16);
    for card in [FOREST, MOUNTAIN, GRIZZLY_BEARS] {
        assert!(s.find_in_hand(P0, &card).is_some(), "{card}");
    }
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&ISLAND)
    );
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn sylvan_library_may_be_declined() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[SYLVAN_LIBRARY])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Draw && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn sylvan_messenger_takes_every_elf_and_bottoms_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[SYLVAN_MESSENGER])
        .library(
            P0,
            &[
                LLANOWAR_ELVES,
                FOREST,
                SHAMAN_OF_SPRING,
                BEAR_CUB,
                SYLVAN_RANGER,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast_creature(&s, &SYLVAN_MESSENGER));
    let messenger = s.find_on_battlefield(P0, &SYLVAN_MESSENGER).unwrap();
    assert!(s.has_keyword(messenger, Keyword::Trample));
    assert!(s.find_in_hand(P0, &LLANOWAR_ELVES).is_some());
    assert!(s.find_in_hand(P0, &SHAMAN_OF_SPRING).is_some());
    // Sylvan Ranger is fifth: not revealed.
    assert!(s.find_in_hand(P0, &SYLVAN_RANGER).is_none());
    // The rest go to the bottom in an order of the player's choosing.
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { bottom: true, .. },
            ..
        })
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![forest, cub]);
    let top = *s.player(P0).library.first().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&SYLVAN_RANGER)
    );
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn sylvan_ranger_may_fetch_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[SYLVAN_RANGER])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_creature(&s, &SYLVAN_RANGER));
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    assert_eq!(card_candidates(&s), vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn sylvan_scrying_fetches_any_land() {
    let s = Scenario::new()
        .hand(P0, &[SYLVAN_SCRYING])
        .library(P0, &[BEAR_CUB, RADIANT_FOUNTAIN, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &SYLVAN_SCRYING, vec![], Payment::from_pool()));
    assert_eq!(card_candidates(&s).len(), 2);
    let fountain = find_in_library(&s, P0, &RADIANT_FOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![fountain]);
    assert!(s.find_in_hand(P0, &RADIANT_FOUNTAIN).is_some());
}

#[test]
fn talons_of_wildwood_pumps_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[TALONS_OF_WILDWOOD])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TALONS_OF_WILDWOOD,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, bears), toughness(&s, bears)), (3, 3));
    assert!(s.has_keyword(bears, Keyword::Trample));

    let s = Scenario::new()
        .graveyard(P0, &[TALONS_OF_WILDWOOD])
        .mana(P0, ManaType::Green, 3)
        .build();
    let talons = s.find_in_graveyard(P0, &TALONS_OF_WILDWOOD).unwrap();
    let i = ability_index(&s, talons, "Return this card");
    let s = resolve_top(&activate(&s, P0, talons, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &TALONS_OF_WILDWOOD).is_some());
}

#[test]
fn vineweft_pumps_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &VINEWEFT, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, cub), toughness(&s, cub)), (3, 3));

    let s = Scenario::new()
        .graveyard(P0, &[VINEWEFT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let web = s.find_in_graveyard(P0, &VINEWEFT).unwrap();
    let i = ability_index(&s, web, "{4}{G}");
    let s = resolve_top(&activate(&s, P0, web, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &VINEWEFT).is_some());
}

#[test]
fn viridian_shaman_destroys_an_artifact_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[VIRIDIAN_SHAMAN])
        .battlefield(P1, &[ORNITHOPTER, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_creature(&s, &VIRIDIAN_SHAMAN);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "only an artifact"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

#[test]
fn vitalize_untaps_only_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[VITALIZE])
        .battlefield_tapped(P0, &[BEAR_CUB, FOREST])
        .battlefield_tapped(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &VITALIZE, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(!s.object(cub).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped);
    assert!(s.object(lions).unwrap().tapped);
}

#[test]
fn vivien_of_the_arkbow_counters_bites_and_overruns() {
    let start = Scenario::new()
        .battlefield(P0, &[VIVIEN_OF_THE_ARKBOW, CRAW_WURM, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P0, &VIVIEN_OF_THE_ARKBOW, CounterKind::Loyalty, 5)
        .build();
    let cub = start.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = start.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let angel = start.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();

    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_OF_THE_ARKBOW,
        "+2:",
        vec![Target::Object(cub)],
    ));
    assert_eq!(plus_counters(&s, cub), 2);

    // Only a creature you don't control can be dealt the damage.
    let vivien = start
        .find_on_battlefield(P0, &VIVIEN_OF_THE_ARKBOW)
        .unwrap();
    let i = ability_index(&start, vivien, "−3:");
    assert!(
        activate(
            &start,
            P0,
            vivien,
            i,
            vec![Target::Object(wurm), Target::Object(cub)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_OF_THE_ARKBOW,
        "−3:",
        vec![Target::Object(wurm), Target::Object(angel)],
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 0);

    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_OF_THE_ARKBOW,
        "−9:",
        vec![],
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (6, 6));
    assert!(s.has_keyword(cub, Keyword::Trample));
    assert_eq!(power(&s, angel), 4);
    assert!(!s.has_keyword(angel, Keyword::Trample));
}

#[test]
fn viviens_crocodile_grows_with_a_vivien() {
    for vivien in [false, true] {
        let mut sc = Scenario::new().battlefield(P0, &[VIVIENS_CROCODILE]);
        if vivien {
            sc = sc.battlefield(P0, &[VIVIEN_REID]);
        }
        let s = sc.build();
        let croc = s.find_on_battlefield(P0, &VIVIENS_CROCODILE).unwrap();
        let expected = if vivien { 4 } else { 3 };
        assert_eq!((power(&s, croc), toughness(&s, croc)), (expected, expected));
    }
}

#[test]
fn viviens_invocation_puts_a_creature_in_that_deals_its_power() {
    let s = Scenario::new()
        .hand(P0, &[VIVIENS_INVOCATION])
        .library(
            P0,
            &[
                FOREST, CRAW_WURM, ISLAND, SWAMP, FOREST, ISLAND, SWAMP, BEAR_CUB,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVIENS_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![wurm]);
    assert!(s.find_on_battlefield(P0, &CRAW_WURM).is_some());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    // The Bear Cub below the top seven stays on top.
    assert_eq!(s.player(P0).library.len(), 7);
}

#[test]
fn viviens_invocation_without_a_creature_triggers_nothing() {
    let s = Scenario::new()
        .hand(P0, &[VIVIENS_INVOCATION])
        .library(P0, &[FOREST, CRAW_WURM, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VIVIENS_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 3);
}

#[test]
fn viviens_jaguar_returns_only_with_a_vivien() {
    for vivien in [false, true] {
        let mut sc = Scenario::new()
            .graveyard(P0, &[VIVIENS_JAGUAR])
            .mana(P0, ManaType::Green, 3);
        if vivien {
            sc = sc.battlefield(P0, &[VIVIEN_REID]);
        }
        let s = sc.build();
        let jaguar = s.find_in_graveyard(P0, &VIVIENS_JAGUAR).unwrap();
        let i = ability_index(&s, jaguar, "{2}{G}");
        let r = activate(&s, P0, jaguar, i, vec![], Payment::from_pool());
        if vivien {
            let s = resolve_top(&r.unwrap());
            assert!(s.find_in_hand(P0, &VIVIENS_JAGUAR).is_some());
        } else {
            assert!(r.is_err());
        }
    }
    let s = Scenario::new().battlefield(P0, &[VIVIENS_JAGUAR]).build();
    let jaguar = s.find_on_battlefield(P0, &VIVIENS_JAGUAR).unwrap();
    assert!(s.has_keyword(jaguar, Keyword::Reach));
}

#[test]
fn vivien_arkbow_ranger_distributes_counters_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ARKBOW_RANGER, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let split = resolve_top(&walker_ability(
        &s,
        &VIVIEN_ARKBOW_RANGER,
        "+1:",
        vec![Target::Object(cub), Target::Object(lions)],
    ));
    assert_eq!(
        (plus_counters(&split, cub), plus_counters(&split, lions)),
        (1, 1)
    );
    assert!(split.has_keyword(cub, Keyword::Trample));
    assert!(split.has_keyword(lions, Keyword::Trample));
    assert_eq!(loyalty_of(&split, &VIVIEN_ARKBOW_RANGER), 5);
    let both = resolve_top(&walker_ability(
        &s,
        &VIVIEN_ARKBOW_RANGER,
        "+1:",
        vec![Target::Object(cub), Target::Object(cub)],
    ));
    assert_eq!(plus_counters(&both, cub), 2);
    assert!(!both.has_keyword(lions, Keyword::Trample));
}

/// "Up to two target creatures" (rules 115.6, 601.2c): zero targets is a
/// legal choice, so the +1 works with no creature on the battlefield.
#[test]
fn vivien_arkbow_ranger_plus_one_with_no_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ARKBOW_RANGER])
        .build();
    let s = resolve_top(&walker_ability(&s, &VIVIEN_ARKBOW_RANGER, "+1:", vec![]));
    assert_eq!(loyalty_of(&s, &VIVIEN_ARKBOW_RANGER), 5);
}

#[test]
fn vivien_arkbow_ranger_bites_a_creature_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ARKBOW_RANGER, CRAW_WURM])
        .battlefield(P1, &[VIVIEN_REID])
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let reid = s.find_on_battlefield(P1, &VIVIEN_REID).unwrap();
    let s = resolve_top(&walker_ability(
        &s,
        &VIVIEN_ARKBOW_RANGER,
        "−3:",
        vec![Target::Object(wurm), Target::Object(reid)],
    ));
    assert!(s.find_in_graveyard(P1, &VIVIEN_REID).is_some());
}

#[test]
fn vivien_arkbow_ranger_wishes_for_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[VIVIEN_ARKBOW_RANGER])
        .counters(P0, &VIVIEN_ARKBOW_RANGER, CounterKind::Loyalty, 1)
        .sideboard(P0, &[LIGHTNING_BOLT, CRAW_WURM])
        .build();
    let s = resolve_top(&walker_ability(&s, &VIVIEN_ARKBOW_RANGER, "−5:", vec![]));
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![1], "only the creature"),
        other => panic!("expected a wish, got {other:?}"),
    }
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &CRAW_WURM).is_some());
}

#[test]
fn vivien_natures_avenger_counters_digs_and_pumps() {
    let start = Scenario::new()
        .battlefield(P0, &[VIVIEN_NATURES_AVENGER, BEAR_CUB])
        .counters(P0, &VIVIEN_NATURES_AVENGER, CounterKind::Loyalty, 3)
        .library(P0, &[FOREST, ISLAND, CRAW_WURM, SWAMP])
        .build();
    let cub = start.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_NATURES_AVENGER,
        "+1:",
        vec![Target::Object(cub)],
    ));
    assert_eq!(plus_counters(&s, cub), 3);

    let swamp = find_in_library(&start, P0, &SWAMP).unwrap();
    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_NATURES_AVENGER,
        "−1:",
        vec![],
    ));
    assert!(s.find_in_hand(P0, &CRAW_WURM).is_some());
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 3);
    assert_eq!(library.first(), Some(&swamp));

    let s = resolve_top(&walker_ability(
        &start,
        &VIVIEN_NATURES_AVENGER,
        "−6:",
        vec![Target::Object(cub)],
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (12, 12));
    assert!(s.has_keyword(cub, Keyword::Trample));
}

#[test]
fn voracious_hydra_doubles_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[VORACIOUS_HYDRA])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VORACIOUS_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = resolve_top(&option(&s, P0, 0));
    let hydra = s.find_on_battlefield(P0, &VORACIOUS_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 6);
    assert!(s.has_keyword(hydra, Keyword::Trample));
}

#[test]
fn voracious_hydra_fights_a_creature_you_dont_control() {
    let s = Scenario::new()
        .hand(P0, &[VORACIOUS_HYDRA])
        .battlefield(P1, &[SAVANNAH_LIONS, BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VORACIOUS_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert!(s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some());
    let hydra = s.find_on_battlefield(P0, &VORACIOUS_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
    assert_eq!(s.object(hydra).unwrap().damage, 2);
}

#[test]
fn voracious_wurm_enters_with_the_life_gained_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[HEALING_SALVE, VORACIOUS_WURM])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &HEALING_SALVE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(s.player(P0).life, 23);
    let s = cast_creature(&s, &VORACIOUS_WURM);
    let wurm = s.find_on_battlefield(P0, &VORACIOUS_WURM).unwrap();
    assert_eq!(plus_counters(&s, wurm), 3);

    let s = Scenario::new()
        .hand(P0, &[VORACIOUS_WURM])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_creature(&s, &VORACIOUS_WURM);
    let wurm = s.find_on_battlefield(P0, &VORACIOUS_WURM).unwrap();
    assert_eq!(plus_counters(&s, wurm), 0);
}

#[test]
fn vorstclaw_is_a_vanilla_seven_seven() {
    let s = Scenario::new().battlefield(P0, &[VORSTCLAW]).build();
    let claw = s.find_on_battlefield(P0, &VORSTCLAW).unwrap();
    assert_eq!((power(&s, claw), toughness(&s, claw)), (7, 7));
}

#[test]
fn waiting_in_the_weeds_makes_cats_per_untapped_forest() {
    let s = Scenario::new()
        .hand(P0, &[WAITING_IN_THE_WEEDS])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAITING_IN_THE_WEEDS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named_count(&s, P0, "Cat Token"), 2);
    assert_eq!(named_count(&s, P1, "Cat Token"), 1);
}

#[test]
fn wakeroot_elemental_untaps_and_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[WAKEROOT_ELEMENTAL])
        .battlefield_tapped(P0, &[FOREST])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let elemental = s.find_on_battlefield(P0, &WAKEROOT_ELEMENTAL).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let i = ability_index(&s, elemental, "Untap target land");
    assert!(
        activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "a land you control"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            elemental,
            i,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(forest).unwrap().tapped);
    assert_eq!((power(&s, forest), toughness(&s, forest)), (5, 5));
    assert!(s.has_keyword(forest, Keyword::Haste));
    let c = s.characteristics(forest).unwrap();
    assert!(c.has_subtype("Elemental") && c.has_subtype("Forest"));
    assert!(c.types.contains(&CardType::Land) && c.types.contains(&CardType::Creature));
}

#[test]
fn wall_of_brambles_regenerates() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_BRAMBLES])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let wall = s.find_on_battlefield(P0, &WALL_OF_BRAMBLES).unwrap();
    assert!(s.has_keyword(wall, Keyword::Defender));
    let i = ability_index(&s, wall, "Regenerate");
    let s = resolve_top(&activate(&s, P0, wall, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(wall)],
        Payment::from_pool(),
    ));
    let o = s.object(wall).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn walls_of_ice_vines_and_wood_defend() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WALL_OF_ICE, WALL_OF_VINES, WALL_OF_WOOD])
        .build();
    let ice = s.find_on_battlefield(P0, &WALL_OF_ICE).unwrap();
    let vines = s.find_on_battlefield(P0, &WALL_OF_VINES).unwrap();
    let wood = s.find_on_battlefield(P0, &WALL_OF_WOOD).unwrap();
    for wall in [ice, vines, wood] {
        assert!(s.has_keyword(wall, Keyword::Defender));
        assert!(
            apply(
                &s,
                GameAction::declare_attackers(
                    P0,
                    vec![AttackDeclaration {
                        attacker: wall,
                        target: AttackTarget::Player(P1),
                    }],
                )
                .build(),
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    assert!(s.has_keyword(vines, Keyword::Reach));
    assert!(!s.has_keyword(wood, Keyword::Reach));
    assert_eq!(toughness(&s, ice), 7);
    assert_eq!(toughness(&s, vines), 3);
    assert_eq!(toughness(&s, wood), 3);
}

#[test]
fn wall_of_mulch_sacrifices_a_wall_to_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[WALL_OF_MULCH, WALL_OF_WOOD, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let mulch = s.find_on_battlefield(P0, &WALL_OF_MULCH).unwrap();
    let wood = s.find_on_battlefield(P0, &WALL_OF_WOOD).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, mulch, "Draw a card");
    let mut not_a_wall = Payment::from_pool();
    not_a_wall.additional = vec![AdditionalCost::Sacrifice(cub)];
    assert!(activate(&s, P0, mulch, i, vec![], not_a_wall).is_err());
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(wood)];
    let s = resolve_top(&activate(&s, P0, mulch, i, vec![], payment).unwrap());
    assert!(s.find_in_graveyard(P0, &WALL_OF_WOOD).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn wanderlust_damages_the_enchanted_creatures_controller_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS])
        .attached(P0, &WANDERLUST, P1, &SAVANNAH_LIONS)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
    // Not on its controller's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn war_mammoth_has_trample() {
    let s = Scenario::new().battlefield(P0, &[WAR_MAMMOTH]).build();
    let mammoth = s.find_on_battlefield(P0, &WAR_MAMMOTH).unwrap();
    assert!(s.has_keyword(mammoth, Keyword::Trample));
}

#[test]
fn warden_of_the_woods_draws_two_when_an_opponent_targets_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WARDEN_OF_THE_WOODS])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .mana(P1, ManaType::Red, 1)
        .build();
    let warden = s.find_on_battlefield(P0, &WARDEN_OF_THE_WOODS).unwrap();
    assert!(s.has_keyword(warden, Keyword::Vigilance));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(warden)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let drew = option(&s, P0, 1);
    assert_eq!(drew.player(P0).hand.len(), 2);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
}

#[test]
fn warthog_has_swampwalk() {
    let s = Scenario::new().battlefield(P0, &[WARTHOG]).build();
    let hog = s.find_on_battlefield(P0, &WARTHOG).unwrap();
    assert!(s.has_keyword(hog, Keyword::Swampwalk));
}

#[test]
fn web_gives_toughness_and_reach() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WEB, P0, &BEAR_CUB)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, cub), toughness(&s, cub)), (2, 4));
    assert!(s.has_keyword(cub, Keyword::Reach));
}

#[test]
fn weird_harvest_lets_each_player_search_for_x_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WEIRD_HARVEST])
        .library(P0, &[FOREST, BEAR_CUB, CRAW_WURM, SAVANNAH_LIONS])
        .library(P1, &[ISLAND, SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_x(&s, P0, &WEIRD_HARVEST, vec![], 2, Payment::from_pool());
    let s = option(&resolve_top(&s), P0, 1);
    let (cub, wurm) = (
        find_in_library(&s, P0, &BEAR_CUB).unwrap(),
        find_in_library(&s, P0, &CRAW_WURM).unwrap(),
    );
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::ChooseCards {
                max, candidates, ..
            },
            ..
        }) => {
            assert_eq!(*player, P0);
            assert_eq!(*max, 2);
            assert_eq!(candidates.len(), 3);
        }
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![cub, wurm]);
    // The opponent searches too, and may find nothing.
    let angel = find_in_library(&s, P1, &SERRA_ANGEL).unwrap();
    assert!(s.player(P0).hand.is_empty(), "101.4, 608.2e");
    let declined = option(&s, P1, 0);
    assert!(declined.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(declined.pending.is_none() && declined.player(P1).hand.is_empty());
    let s = option(&s, P1, 1);
    let found = choose(&s, P1, vec![angel]);
    assert!(found.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(found.find_in_hand(P0, &CRAW_WURM).is_some());
    assert!(found.find_in_hand(P0, &SAVANNAH_LIONS).is_none());
    assert!(found.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let none = choose(&s, P1, vec![]);
    assert!(none.player(P1).hand.is_empty());
}

#[test]
fn whirling_dervish_grows_after_damaging_an_opponent() {
    let s = Scenario::new().battlefield(P0, &[WHIRLING_DERVISH]).build();
    let dervish = s.find_on_battlefield(P0, &WHIRLING_DERVISH).unwrap();
    let s = hit_unblocked(&s, dervish);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, dervish), 1);

    // No damage dealt: no trigger.
    let s = Scenario::new().battlefield(P0, &[WHIRLING_DERVISH]).build();
    let dervish = s.find_on_battlefield(P0, &WHIRLING_DERVISH).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(plus_counters(&s, dervish), 0);
}

#[test]
fn whirling_dervish_has_protection_from_black() {
    let s = Scenario::new()
        .battlefield(P1, &[WHIRLING_DERVISH])
        .hand(P0, &[DISFIGURE, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 2)
        .build();
    let dervish = s.find_on_battlefield(P1, &WHIRLING_DERVISH).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DISFIGURE,
            vec![Target::Object(dervish)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn wild_instincts_pumps_then_fights() {
    let s = Scenario::new()
        .hand(P0, &[WILD_INSTINCTS])
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_INSTINCTS,
        vec![Target::Object(wurm), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (8, 6));
    assert_eq!(s.object(wurm).unwrap().damage, 4);
}

#[test]
fn wildwood_patrol_has_trample() {
    let s = Scenario::new().battlefield(P0, &[WILDWOOD_PATROL]).build();
    let patrol = s.find_on_battlefield(P0, &WILDWOOD_PATROL).unwrap();
    assert!(s.has_keyword(patrol, Keyword::Trample));
}

#[test]
fn windstorm_damages_each_flier() {
    let s = Scenario::new()
        .hand(P0, &[WINDSTORM])
        .battlefield(P0, &[BIRDS_OF_PARADISE, CRAW_WURM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 5)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast_x(&s, P0, &WINDSTORM, vec![], 4, Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_graveyard(P0, &BIRDS_OF_PARADISE).is_some());
    assert_eq!(s.object(wurm).unwrap().damage, 0);
}

#[test]
fn wing_snare_destroys_only_a_flier() {
    let s = Scenario::new()
        .hand(P0, &[WING_SNARE])
        .battlefield(P1, &[SERRA_ANGEL, CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &WING_SNARE,
            vec![Target::Object(wurm)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &WING_SNARE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn witchstalker_grows_when_an_opponent_casts_blue_or_black_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[WITCHSTALKER])
        .hand(P1, &[DARK_RITUAL, LIGHTNING_BOLT])
        .mana(P1, ManaType::Black, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let stalker = s.find_on_battlefield(P0, &WITCHSTALKER).unwrap();
    assert!(s.has_keyword(stalker, Keyword::Hexproof));
    // P0 passes; P1 casts at instant speed on P0's turn.
    let s = act(&s, GameAction::pass(P0));
    let ritual = cast(&s, P1, &DARK_RITUAL, vec![], Payment::from_pool());
    assert_eq!(ritual.stack.len(), 2);
    let ritual = resolve_top(&ritual);
    assert_eq!(plus_counters(&ritual, stalker), 1);
    // A red spell doesn't count.
    let bolt = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(bolt.stack.len(), 1);

    // Not on the opponent's own turn.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WITCHSTALKER])
        .hand(P1, &[DARK_RITUAL])
        .mana(P1, ManaType::Black, 1)
        .build();
    let s = cast(&s, P1, &DARK_RITUAL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn wolfkin_bond_makes_a_wolf_and_pumps() {
    let s = Scenario::new()
        .hand(P0, &[WOLFKIN_BOND])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOLFKIN_BOND,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
    assert_eq!(named_count(&s, P0, "Wolf Token"), 1);
}

#[test]
fn wolfriders_saddle_rides_a_new_wolf() {
    let s = Scenario::new()
        .hand(P0, &[WOLFRIDERS_SADDLE])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WOLFRIDERS_SADDLE,
        vec![],
        Payment::from_pool(),
    )));
    let wolf = s.find_on_battlefield_named(P0, "Wolf Token").unwrap();
    let saddle = s.find_on_battlefield(P0, &WOLFRIDERS_SADDLE).unwrap();
    assert_eq!(s.object(saddle).unwrap().attached_to, Some(wolf));
    assert_eq!((power(&s, wolf), toughness(&s, wolf)), (3, 3));
}

#[test]
fn wolfriders_saddle_limits_blockers_to_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &WOLFRIDERS_SADDLE, P0, &BEAR_CUB)
        .battlefield(P1, &[SAVANNAH_LIONS, CRAW_WURM])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let blocks = |pairs: Vec<(ObjectId, ObjectId)>| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                pairs
                    .into_iter()
                    .map(|(blocker, attacker)| BlockDeclaration { blocker, attacker })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(vec![(lions, cub), (wurm, cub)]).is_err());
    assert!(blocks(vec![(wurm, cub)]).is_ok());
}

#[test]
fn woodborn_behemoth_grows_with_eight_lands() {
    for lands in [7, 8] {
        let s = Scenario::new()
            .battlefield(P0, &[WOODBORN_BEHEMOTH])
            .battlefield(P0, &vec![FOREST; lands])
            .build();
        let behemoth = s.find_on_battlefield(P0, &WOODBORN_BEHEMOTH).unwrap();
        let big = lands == 8;
        let expected = if big { 8 } else { 4 };
        assert_eq!(
            (power(&s, behemoth), toughness(&s, behemoth)),
            (expected, expected)
        );
        assert_eq!(s.has_keyword(behemoth, Keyword::Trample), big);
    }
}

#[test]
fn woodland_bellower_fetches_a_small_nonlegendary_green_creature() {
    let s = Scenario::new()
        .hand(P0, &[WOODLAND_BELLOWER])
        .library(
            P0,
            &[
                CRAW_WURM,
                LLANOWAR_ELVES,
                SAVANNAH_LIONS,
                YISAN_THE_WANDERER_BARD,
            ],
        )
        .mana(P0, ManaType::Green, 6)
        .build();
    let elves = find_in_library(&s, P0, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast_creature(&s, &WOODLAND_BELLOWER));
    let s = option(&s, P0, 1);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![elves]),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![elves]);
    assert!(s.find_on_battlefield(P0, &LLANOWAR_ELVES).is_some());
}

#[test]
fn woodland_champion_grows_per_token_entering() {
    let s = Scenario::new()
        .hand(P0, &[WAITING_IN_THE_WEEDS])
        .battlefield(P0, &[WOODLAND_CHAMPION, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let champion = s.find_on_battlefield(P0, &WOODLAND_CHAMPION).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WAITING_IN_THE_WEEDS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "one trigger for both tokens");
    let s = resolve_top(&s);
    assert_eq!(plus_counters(&s, champion), 2);
}

#[test]
fn woodland_mystic_taps_for_green() {
    let s = Scenario::new().battlefield(P0, &[WOODLAND_MYSTIC]).build();
    let mystic = s.find_on_battlefield(P0, &WOODLAND_MYSTIC).unwrap();
    let s = act(&s, GameAction::activate(P0, mystic, 0).build());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
}

#[test]
fn worldly_tutor_puts_a_creature_on_top() {
    let s = Scenario::new()
        .hand(P0, &[WORLDLY_TUTOR])
        .library(P0, &[FOREST, ISLAND, CRAW_WURM, SWAMP])
        .mana(P0, ManaType::Green, 1)
        .build();
    let wurm = find_in_library(&s, P0, &CRAW_WURM).unwrap();
    let s = resolve_top(&cast(&s, P0, &WORLDLY_TUTOR, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![wurm]);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 4);
    assert_eq!(library.first(), Some(&wurm));
}

#[test]
fn wyluli_wolf_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[WYLULI_WOLF, BEAR_CUB])
        .build();
    let wolf = s.find_on_battlefield(P0, &WYLULI_WOLF).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, wolf, "+1/+1");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wolf,
            i,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!((power(&s, cub), toughness(&s, cub)), (3, 3));
    assert!(s.object(wolf).unwrap().tapped);
}

#[test]
fn yavimaya_enchantress_counts_every_enchantment() {
    let s = Scenario::new()
        .battlefield(P0, &[YAVIMAYA_ENCHANTRESS, ZENDIKARS_ROIL])
        .battlefield(P1, &[ZENDIKARS_ROIL])
        .build();
    let enchantress = s.find_on_battlefield(P0, &YAVIMAYA_ENCHANTRESS).unwrap();
    assert_eq!((power(&s, enchantress), toughness(&s, enchantress)), (4, 4));
}

#[test]
fn yavimaya_wurm_has_trample() {
    let s = Scenario::new().battlefield(P0, &[YAVIMAYA_WURM]).build();
    let wurm = s.find_on_battlefield(P0, &YAVIMAYA_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Trample));
    assert_eq!((power(&s, wurm), toughness(&s, wurm)), (6, 4));
}

#[test]
fn yevas_forcemage_pumps_a_creature_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[YEVAS_FORCEMAGE])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = cast_creature(&s, &YEVAS_FORCEMAGE);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(lions)]));
    assert_eq!((power(&s, lions), toughness(&s, lions)), (4, 3));
}

#[test]
fn yeva_lets_green_creatures_be_cast_at_instant_speed() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[YEVA_NATURES_HERALD])
        .hand(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let yeva = s.find_on_battlefield(P0, &YEVA_NATURES_HERALD).unwrap();
    assert!(s.has_keyword(yeva, Keyword::Flash));
    assert!(try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn yisan_fetches_a_creature_with_mana_value_equal_to_his_verses() {
    let s = Scenario::new()
        .battlefield(P0, &[YISAN_THE_WANDERER_BARD])
        .counters(
            P0,
            &YISAN_THE_WANDERER_BARD,
            CounterKind::Named("verse".into()),
            1,
        )
        .library(P0, &[LLANOWAR_ELVES, BEAR_CUB, CRAW_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let yisan = s.find_on_battlefield(P0, &YISAN_THE_WANDERER_BARD).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, yisan, "verse counter");
    let s = resolve_top(&activate(&s, P0, yisan, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(yisan)
            .unwrap()
            .counter(&CounterKind::Named("verse".into())),
        2
    );
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![cub], "mana value 2 only"),
        other => panic!("expected a search, got {other:?}"),
    }
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn zendikars_roil_makes_an_elemental_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[ZENDIKARS_ROIL])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_top(&play_land(&s, P0, &FOREST));
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!((power(&s, elemental), toughness(&s, elemental)), (2, 2));
}

#[test]
fn zodiac_monkey_has_forestwalk() {
    let s = Scenario::new().battlefield(P0, &[ZODIAC_MONKEY]).build();
    let monkey = s.find_on_battlefield(P0, &ZODIAC_MONKEY).unwrap();
    assert!(s.has_keyword(monkey, Keyword::Forestwalk));
}

// ----- Tangle Spider to Trufflesnout -----

#[test]
fn vanilla_and_keyword_tangle_spider_tree_monkey_thornhide_wolves_trained_armodon() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                TANGLE_SPIDER,
                TREE_MONKEY,
                THORNHIDE_WOLVES,
                TRAINED_ARMODON,
            ],
        )
        .build();
    let spider = s.find_on_battlefield(P0, &TANGLE_SPIDER).unwrap();
    assert!(s.has_keyword(spider, Keyword::Flash) && s.has_keyword(spider, Keyword::Reach));
    let monkey = s.find_on_battlefield(P0, &TREE_MONKEY).unwrap();
    assert!(s.has_keyword(monkey, Keyword::Reach));
    let wolves = s.find_on_battlefield(P0, &THORNHIDE_WOLVES).unwrap();
    assert_eq!((power(&s, wolves), toughness(&s, wolves)), (4, 5));
    let armodon = s.find_on_battlefield(P0, &TRAINED_ARMODON).unwrap();
    assert_eq!((power(&s, armodon), toughness(&s, armodon)), (3, 3));
}

#[test]
fn tangle_spider_can_be_cast_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TANGLE_SPIDER])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &TANGLE_SPIDER, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &TANGLE_SPIDER).is_some());
}

#[test]
fn tarpan_gains_a_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[TARPAN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let tarpan = s.find_on_battlefield(P0, &TARPAN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(tarpan)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 21);
}

#[test]
fn terra_stomper_cant_be_countered_and_tramples() {
    let s = Scenario::new()
        .mana(P0, ManaType::Green, 6)
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[TERRA_STOMPER])
        .hand(P1, &[CANCEL])
        .build();
    let s = cast(&s, P0, &TERRA_STOMPER, vec![], Payment::from_pool());
    let stomper = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &CANCEL,
        vec![Target::Object(stomper)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    let stomper = s.find_on_battlefield(P0, &TERRA_STOMPER).unwrap();
    assert!(s.has_keyword(stomper, Keyword::Trample));
}

#[test]
fn thicket_crasher_gives_other_elementals_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[THICKET_CRASHER, AIR_ELEMENTAL, BEAR_CUB])
        .battlefield(P1, &[EARTH_ELEMENTAL])
        .build();
    let crasher = s.find_on_battlefield(P0, &THICKET_CRASHER).unwrap();
    let air = s.find_on_battlefield(P0, &AIR_ELEMENTAL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let earth = s.find_on_battlefield(P1, &EARTH_ELEMENTAL).unwrap();
    assert!(s.has_keyword(crasher, Keyword::Trample));
    assert!(s.has_keyword(air, Keyword::Trample));
    assert!(!s.has_keyword(cub, Keyword::Trample));
    assert!(!s.has_keyword(earth, Keyword::Trample));
}

/// "Each player shuffles all cards from their hand and all permanents they
/// own into their library, then draws that many cards. Each player may put
/// any number of land cards from their hand onto the battlefield. Exile The
/// Great Aurora."
#[test]
fn the_great_aurora_reshuffles_everything_and_redraws() {
    let token = CardDefinition::creature_token("Saproling", &[Color::Green], &["Saproling"], 1, 1);
    let s = Scenario::new()
        .hand(P0, &[THE_GREAT_AURORA, SWAMP])
        .mana(P0, ManaType::Green, 9)
        .battlefield(P0, &[FOREST, BEAR_CUB])
        .permanent(P0, token)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[MOUNTAIN, PLAINS])
        .battlefield(P1, &[ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &THE_GREAT_AURORA,
        vec![],
        Payment::from_pool(),
    ));
    // P0 drew 4 (for the Forest, the Bear Cub, the token and the Swamp),
    // P1 3; each puts every land drawn onto the battlefield.
    while let Some(Decision::EffectChoice {
        player,
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = s.pending.clone()
    {
        s = choose(&s, player, candidates);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let lands = |p: PlayerId| {
        s.permanents()
            .filter(|o| o.controller == p && o.card.is_land())
            .count()
    };
    let hand = |p: PlayerId| s.player(p).hand.len();
    // Every land drawn went onto the battlefield; the rest stayed in hand.
    assert_eq!(lands(P0) + hand(P0), 4);
    assert_eq!(lands(P1) + hand(P1), 3);
    assert!(
        s.player(P0)
            .hand
            .iter()
            .all(|c| !s.object(*c).unwrap().card.is_land())
    );
    assert!(
        s.player(P1)
            .hand
            .iter()
            .all(|c| !s.object(*c).unwrap().card.is_land())
    );
    assert_eq!(s.player(P0).library.len() + hand(P0) + lands(P0), 3 + 4);
    assert_eq!(s.player(P1).library.len() + hand(P1) + lands(P1), 2 + 3);
    assert!(s.permanents().all(|o| o.card.name != "Saproling Token"));
    assert!(
        s.exile
            .iter()
            .any(|c| s.object(*c).unwrap().card.name == "The Great Aurora")
    );
}

#[test]
fn thorn_lieutenant_makes_an_elf_when_an_opponent_targets_it_and_pumps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THORN_LIEUTENANT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &THORN_LIEUTENANT).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(lieutenant)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Elf Warrior Token"), 1);

    let s = Scenario::new()
        .battlefield(P0, &[THORN_LIEUTENANT])
        .mana(P0, ManaType::Green, 6)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &THORN_LIEUTENANT).unwrap();
    let i = ability_index(&s, lieutenant, "+4/+4");
    let s = resolve_top(&activate(&s, P0, lieutenant, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, lieutenant), toughness(&s, lieutenant)), (6, 7));
}

#[test]
fn thorn_lieutenant_ignores_its_controllers_own_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[THORN_LIEUTENANT])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let lieutenant = s.find_on_battlefield(P0, &THORN_LIEUTENANT).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(lieutenant)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn thoughtleech_may_gain_life_when_an_opponents_island_taps() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[THOUGHTLEECH, ISLAND])
        .battlefield(P1, &[ISLAND, FOREST])
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = activate(&s, P1, island, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert_eq!(yes.player(P0).life, 21);
    let no = option(&s, P0, 0);
    assert_eq!(no.player(P0).life, 20);
    // A Forest doesn't trigger it.
    let forest = yes.find_on_battlefield(P1, &FOREST).unwrap();
    let s = activate(&yes, P1, forest, 0, vec![], Payment::default()).unwrap();
    assert!(s.stack.is_empty());
}

#[test]
fn thragtusk_gains_five_life_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[THRAGTUSK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_creature(&s, &THRAGTUSK));
    assert_eq!(s.player(P0).life, 25);
}

#[test]
fn thragtusk_leaves_a_beast_when_bounced() {
    let s = Scenario::new()
        .battlefield(P0, &[THRAGTUSK])
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let tusk = s.find_on_battlefield(P0, &THRAGTUSK).unwrap();
    // Leaving for the hand counts, not only dying.
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        vec![Target::Object(tusk)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &THRAGTUSK).is_some());
    assert_eq!(named_count(&s, P0, "Beast Token"), 1);
}

#[test]
fn timberpack_wolf_grows_with_other_timberpack_wolves_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[TIMBERPACK_WOLF, TIMBERPACK_WOLF, TIMBERPACK_WOLF])
        .battlefield(P1, &[TIMBERPACK_WOLF])
        .build();
    for wolf in s.find_all_on_battlefield(P0, &TIMBERPACK_WOLF) {
        assert_eq!((power(&s, wolf), toughness(&s, wolf)), (4, 4));
    }
    let theirs = s.find_on_battlefield(P1, &TIMBERPACK_WOLF).unwrap();
    assert_eq!(power(&s, theirs), 2);
}

#[test]
fn titanic_growth_gives_plus_four_plus_four() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TITANIC_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TITANIC_GROWTH,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((power(&s, cub), toughness(&s, cub)), (6, 6));
}

#[test]
fn track_down_scries_then_draws_on_a_creature_or_land() {
    let s = Scenario::new()
        .hand(P0, &[TRACK_DOWN])
        .library(P0, &[SHOCK, BEAR_CUB, FOREST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let bear = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &TRACK_DOWN, vec![], Payment::from_pool()));
    // Shock to the bottom: the Bear Cub is revealed, a creature: draw it.
    let bottomed = choose(&s, P0, vec![shock]);
    assert_eq!(bottomed.player(P0).hand.len(), 1);
    assert!(bottomed.find_in_hand(P0, &BEAR_CUB).is_some());
    // Shock stays on top: no draw.
    let kept = keep_all(&s);
    assert!(kept.player(P0).hand.is_empty());
    // A land on top draws too.
    let landed = choose(&s, P0, vec![shock, bear]);
    assert_eq!(landed.player(P0).hand.len(), 1);
    assert!(landed.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn tranquil_grove_destroys_all_other_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANQUIL_GROVE, FASTBOND])
        .battlefield(P1, &[THOUGHTLEECH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let grove = s.find_on_battlefield(P0, &TRANQUIL_GROVE).unwrap();
    let i = ability_index(&s, grove, "Destroy all other");
    let s = resolve_top(&activate(&s, P0, grove, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &TRANQUIL_GROVE).is_some());
    assert!(s.find_in_graveyard(P0, &FASTBOND).is_some());
    assert!(s.find_in_graveyard(P1, &THOUGHTLEECH).is_some());
}

#[test]
fn tranquility_destroys_all_enchantments() {
    let s = Scenario::new()
        .battlefield(P0, &[FASTBOND, BEAR_CUB])
        .battlefield(P1, &[THOUGHTLEECH])
        .hand(P0, &[TRANQUILITY])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &TRANQUILITY, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &FASTBOND).is_some());
    assert!(s.find_in_graveyard(P1, &THOUGHTLEECH).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn treefolk_seedlings_toughness_counts_your_forests() {
    let s = Scenario::new()
        .battlefield(P0, &[TREEFOLK_SEEDLINGS, FOREST, FOREST, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let seedlings = s.find_on_battlefield(P0, &TREEFOLK_SEEDLINGS).unwrap();
    assert_eq!((power(&s, seedlings), toughness(&s, seedlings)), (2, 3));
}

#[test]
fn treetop_bracers_pumps_and_only_flyers_may_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &TREETOP_BRACERS, P0, &BEAR_CUB)
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!((power(&s, cub), toughness(&s, cub)), (3, 3));
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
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
    blocks(&s, &[(angel, cub)]);
}

#[test]
fn troll_ascetic_has_hexproof_and_regenerates() {
    regenerates_from_a_bolt(TROLL_ASCETIC, 1);
    let s = Scenario::new().battlefield(P0, &[TROLL_ASCETIC]).build();
    let troll = s.find_on_battlefield(P0, &TROLL_ASCETIC).unwrap();
    assert!(s.has_keyword(troll, Keyword::Hexproof));
}

#[test]
fn trollhide_pumps_and_grants_regeneration() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &TROLLHIDE, P0, &BEAR_CUB)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((power(&s, cub), toughness(&s, cub)), (4, 4));
    let i = ability_index(&s, cub, "Regenerate");
    let s = resolve_top(&activate(&s, P0, cub, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let o = s.object(cub).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn trufflesnout_grows_or_gains_four_life() {
    let s = Scenario::new()
        .hand(P0, &[TRUFFLESNOUT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast_creature(&s, &TRUFFLESNOUT);
    assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
    let snout = s.find_on_battlefield(P0, &TRUFFLESNOUT).unwrap();
    let counter = resolve_top(&option(&s, P0, 0));
    assert_eq!(plus_counters(&counter, snout), 1);
    assert_eq!(counter.player(P0).life, 20);
    let life = resolve_top(&option(&s, P0, 1));
    assert_eq!(plus_counters(&life, snout), 0);
    assert_eq!(life.player(P0).life, 24);
}

// ----- Tsunami to Vine Trellis -----

#[test]
fn tsunami_destroys_all_islands() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[TSUNAMI])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &TSUNAMI, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn uktabi_orangutan_destroys_an_artifact_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[UKTABI_ORANGUTAN])
        .battlefield(P1, &[ORNITHOPTER, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let thopter = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast_creature(&s, &UKTABI_ORANGUTAN);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(thopter)]));
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_some());
}

#[test]
fn uktabi_wildcats_counts_forests_and_regenerates_for_one() {
    let s = Scenario::new()
        .battlefield(P0, &[UKTABI_WILDCATS, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let cats = s.find_on_battlefield(P0, &UKTABI_WILDCATS).unwrap();
    assert_eq!((power(&s, cats), toughness(&s, cats)), (3, 3));
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, cats, "Regenerate");
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Sacrifice(forest)];
    let s = resolve_top(&activate(&s, P0, cats, i, vec![], payment).unwrap());
    assert_eq!((power(&s, cats), toughness(&s, cats)), (2, 2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(cats)],
        Payment::from_pool(),
    ));
    let o = s.object(cats).expect("regenerated");
    assert!(o.is_on_battlefield() && o.tapped);
}

#[test]
fn undergrowth_scavenger_enters_with_a_counter_per_creature_card_in_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[UNDERGROWTH_SCAVENGER])
        .graveyard(P0, &[BEAR_CUB, FOREST])
        .graveyard(P1, &[SERRA_ANGEL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_creature(&s, &UNDERGROWTH_SCAVENGER);
    let scavenger = s.find_on_battlefield(P0, &UNDERGROWTH_SCAVENGER).unwrap();
    assert_eq!(plus_counters(&s, scavenger), 2);
    assert_eq!((power(&s, scavenger), toughness(&s, scavenger)), (2, 2));
}

#[test]
fn unseen_walker_forestwalks_and_gives_forestwalk() {
    let s = Scenario::new()
        .battlefield(P0, &[UNSEEN_WALKER, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let walker = s.find_on_battlefield(P0, &UNSEEN_WALKER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(walker, Keyword::Forestwalk));
    assert!(!s.has_keyword(cub, Keyword::Forestwalk));
    let i = ability_index(&s, walker, "gains forestwalk");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            walker,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(cub, Keyword::Forestwalk));
}

#[test]
fn untamed_wilds_puts_a_basic_land_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[UNTAMED_WILDS])
        .library(P0, &[SHOCK, FOREST, THORNWOOD_FALLS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let falls = find_in_library(&s, P0, &THORNWOOD_FALLS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &UNTAMED_WILDS, vec![], Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCards { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a search, got {:?}", s.pending);
    };
    assert!(candidates.contains(&forest) && !candidates.contains(&falls));
    let s = choose(&s, P0, vec![forest]);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(!s.object(forest).unwrap().tapped);
}

#[test]
fn ursine_champion_becomes_a_bear_berserker_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[URSINE_CHAMPION])
        .mana(P0, ManaType::Green, 12)
        .build();
    let champion = s.find_on_battlefield(P0, &URSINE_CHAMPION).unwrap();
    let i = ability_index(&s, champion, "Bear Berserker");
    let s = resolve_top(&activate(&s, P0, champion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((power(&s, champion), toughness(&s, champion)), (5, 5));
    let c = s.characteristics(champion).unwrap();
    assert!(c.has_subtype("Bear") && c.has_subtype("Berserker") && !c.has_subtype("Human"));
    assert!(activate(&s, P0, champion, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn utopia_tree_adds_one_mana_of_any_color() {
    let s = Scenario::new().battlefield(P0, &[UTOPIA_TREE]).build();
    let tree = s.find_on_battlefield(P0, &UTOPIA_TREE).unwrap();
    let s = activate_for_mana(&s, P0, tree, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert!(s.object(tree).unwrap().tapped);
}

#[test]
fn vanilla_and_keyword_vastwood_gorger_vigilant_baloth() {
    let s = Scenario::new()
        .battlefield(P0, &[VASTWOOD_GORGER, VIGILANT_BALOTH])
        .build();
    let gorger = s.find_on_battlefield(P0, &VASTWOOD_GORGER).unwrap();
    assert_eq!((power(&s, gorger), toughness(&s, gorger)), (5, 6));
    let baloth = s.find_on_battlefield(P0, &VIGILANT_BALOTH).unwrap();
    assert_eq!((power(&s, baloth), toughness(&s, baloth)), (5, 5));
    assert!(s.has_keyword(baloth, Keyword::Vigilance));
}

#[test]
fn vastwood_hydra_enters_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[VASTWOOD_HYDRA])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VASTWOOD_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = s.find_on_battlefield(P0, &VASTWOOD_HYDRA).unwrap();
    assert_eq!(plus_counters(&s, hydra), 3);
}

#[test]
fn vastwood_hydra_distributes_its_counters_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[VASTWOOD_HYDRA, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &VASTWOOD_HYDRA, CounterKind::PlusOnePlusOne, 3)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let hydra = s.find_on_battlefield(P0, &VASTWOOD_HYDRA).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hydra)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let declined = option(&s, P0, 0);
    assert_eq!(plus_counters(&declined, cub), 0);
    let s = option(&s, P0, 1);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::DistributeCounters { candidates, .. },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a distribution, got {:?}", s.pending);
    };
    assert_eq!(candidates.len(), 2, "only creatures you control");
    let s = choose(&s, P0, vec![cub, cub, lions]);
    assert_eq!(plus_counters(&s, cub), 2);
    assert_eq!(plus_counters(&s, lions), 1);
}

#[test]
fn venom_destroys_the_non_wall_creature_its_creature_blocks_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRAW_WURM, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &VENOM, P1, &BEAR_CUB)
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[wurm], P1));
    let s = blocks(&s, &[(cub, wurm)]);
    let s = through_end_of_combat(&s);
    assert!(s.find_in_graveyard(P0, &CRAW_WURM).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
}

#[test]
fn venom_destroys_the_non_wall_creature_blocking_its_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &VENOM, P0, &BEAR_CUB)
        .battlefield(P1, &[CRAW_WURM, WALL_OF_JUNK])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &CRAW_WURM).unwrap();
    let wall = s.find_on_battlefield(P1, &WALL_OF_JUNK).unwrap();
    let s = to_blockers(&attack(&s, P0, &[cub], P1));
    let venom = s.find_on_battlefield(P0, &VENOM).unwrap();
    let s = blocks(&s, &[(wurm, cub), (wall, cub)]);
    // Once for the Wurm, not for the Wall.
    let venom_triggers = s
        .stack
        .iter()
        .filter(|e| e.source_object() == venom)
        .count();
    assert_eq!(venom_triggers, 1);
    let s = through_end_of_combat(&s);
    assert!(s.find_in_graveyard(P1, &CRAW_WURM).is_some());
    // Wall of Junk goes back to its owner's hand by its own trigger, not
    // to the graveyard.
    assert!(s.find_in_graveyard(P1, &WALL_OF_JUNK).is_none());
}

#[test]
fn venom_sliver_gives_slivers_you_control_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[VENOM_SLIVER, PREDATORY_SLIVER, BEAR_CUB])
        .battlefield(P1, &[PREDATORY_SLIVER])
        .build();
    let venom = s.find_on_battlefield(P0, &VENOM_SLIVER).unwrap();
    let predatory = s.find_on_battlefield(P0, &PREDATORY_SLIVER).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let theirs = s.find_on_battlefield(P1, &PREDATORY_SLIVER).unwrap();
    assert!(s.has_keyword(venom, Keyword::Deathtouch));
    assert!(s.has_keyword(predatory, Keyword::Deathtouch));
    assert!(!s.has_keyword(cub, Keyword::Deathtouch));
    assert!(!s.has_keyword(theirs, Keyword::Deathtouch));
}

#[test]
fn verdant_force_makes_a_saproling_each_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[VERDANT_FORCE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // The opponent's upkeep.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Saproling Token"), 1);
    // And P0's own.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep
    });
    let s = resolve_top(&s);
    assert_eq!(named_count(&s, P0, "Saproling Token"), 2);
}

#[test]
fn verduran_enchantress_may_draw_on_an_enchantment_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDURAN_ENCHANTRESS])
        .hand(P0, &[FASTBOND, BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &FASTBOND, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &FOREST).is_some());
    let no = option(&s, P0, 0);
    assert!(no.find_in_hand(P0, &FOREST).is_none());
    // A creature spell doesn't trigger it.
    let s = resolve_top(&no);
    assert!(s.find_on_battlefield(P0, &FASTBOND).is_some());
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

#[test]
fn vernal_bloom_adds_green_for_every_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[VERNAL_BLOOM, FOREST, ISLAND])
        .battlefield(P1, &[FOREST])
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    let tapped = activate(&s, P0, forest, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 2);
    assert!(tapped.stack.is_empty());
    let tapped = activate(&s, P0, island, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(tapped.player(P0).mana_pool.total(), 1);
    // The opponent's Forest: the mana is theirs.
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = GameState {
        priority: Some(P1),
        ..s
    };
    let s = activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P1).mana_pool.total(), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn vine_mare_has_hexproof_and_cant_be_blocked_by_black_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VINE_MARE])
        .battlefield(P1, &[SCATHE_ZOMBIES, BEAR_CUB])
        .build();
    let mare = s.find_on_battlefield(P0, &VINE_MARE).unwrap();
    let zombies = s.find_on_battlefield(P1, &SCATHE_ZOMBIES).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(mare, Keyword::Hexproof));
    let s = to_blockers(&attack(&s, P0, &[mare], P1));
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: zombies,
                    attacker: mare
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    blocks(&s, &[(cub, mare)]);
}

#[test]
fn vine_snare_prevents_combat_damage_from_creatures_with_power_four_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[VINE_SNARE])
        .battlefield(P0, &[CRAW_WURM, BEAR_CUB])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .build();
    let wurm = s.find_on_battlefield(P0, &CRAW_WURM).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = attack(&s, P0, &[wurm, cub], P1);
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(&s, P1, &VINE_SNARE, vec![], Payment::tap(&forests)));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    // Only the 6/4 Wurm's damage gets through.
    assert_eq!(s.player(P1).life, 14);
}

#[test]
fn vine_trellis_is_a_defender_that_taps_for_green() {
    let s = Scenario::new().battlefield(P0, &[VINE_TRELLIS]).build();
    let trellis = s.find_on_battlefield(P0, &VINE_TRELLIS).unwrap();
    assert!(s.has_keyword(trellis, Keyword::Defender));
    // Index 1: Defender comes first.
    let s = activate(&s, P0, trellis, 1, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
}

// ----- Rulings ----------------------------------------------------------------

/// Passes priority until the stack is empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Rhox attacks, a Bear Cub blocks, and the damage-assignment choice is
/// pending.
fn rhox_blocked_by_a_bear() -> (GameState, ObjectId, Target, u32) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RHOX])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let rhox = s.find_on_battlefield(P0, &RHOX).unwrap();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = to_blockers(&attack(&s, P0, &[rhox], P1));
    let s = blocks(&s, &[(bear, rhox)]);
    let s = advance_until(&s, |s| s.pending.is_some());
    let Some(Decision::AssignCombatDamage {
        amount,
        as_though_unblocked: Some(to),
        ..
    }) = s.pending.clone()
    else {
        panic!(
            "expected the as-though-unblocked choice, got {:?}",
            s.pending
        );
    };
    (s, bear, to, amount)
}

#[test]
fn rhox_may_assign_all_its_damage_to_the_blocker_instead() {
    let (s, bear, _, amount) = rhox_blocked_by_a_bear();
    let s = act(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![DamageAssignment {
                target: Target::Object(bear),
                amount,
            }],
        },
    );
    assert_eq!(s.player(P1).life, 20);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

#[test]
fn rhox_cannot_split_its_damage_between_the_blocker_and_the_player() {
    // Ruling: all to the blockers or all to the player, no split.
    let (s, bear, to, amount) = rhox_blocked_by_a_bear();
    let split = apply(
        &s,
        GameAction::AssignCombatDamage {
            player: P0,
            assignment: vec![
                DamageAssignment {
                    target: Target::Object(bear),
                    amount: 2,
                },
                DamageAssignment {
                    target: to,
                    amount: amount - 2,
                },
            ],
        },
        &ApplyFlags::NONE,
    );
    assert!(split.is_err());
}

#[test]
fn rootwalla_cannot_be_activated_by_a_new_controller_the_same_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[ROOTWALLA, FOREST, FOREST])
        .hand(P0, &[MIND_CONTROL])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let walla = s.find_on_battlefield(P1, &ROOTWALLA).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = cast(
        &s,
        P0,
        &MIND_CONTROL,
        vec![Target::Object(walla)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, walla, "+2/+2");
    let s = activate(&s, P1, walla, i, vec![], Payment::tap(&forests)).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &ROOTWALLA).is_some(), "stolen");
    let walla = s.find_on_battlefield(P0, &ROOTWALLA).unwrap();
    let s = Scenario::new().mana(P0, ManaType::Green, 2).add_to(&s);
    assert!(activate(&s, P0, walla, i, vec![], Payment::from_pool()).is_err());
}

#[test]
fn upwelling_stops_keeping_mana_once_it_has_left() {
    let s = Scenario::new()
        .battlefield(P0, &[UPWELLING, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let upwelling = s.find_on_battlefield(P0, &UPWELLING).unwrap();
    let plains = s.find_all_on_battlefield(P0, &PLAINS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(upwelling)],
        Payment::tap(&plains),
    ));
    assert!(s.find_on_battlefield(P0, &UPWELLING).is_none());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 2);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 0);
}

/// P0 has Abundance and casts Twitch (drawing a card) on a Bear Cub with
/// `library` as their library; the draw's replacement question is pending.
fn abundance_draw(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[ABUNDANCE, BEAR_CUB])
        .hand(P0, &[TWITCH])
        .library(P0, library)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TWITCH,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    // Decline the optional tap.
    option(&s, P0, 0)
}

/// Draws with Abundance: apply the replacement (1), then choose lands (0) or
/// nonlands (1).
fn abundance_choose(s: &GameState, nonland: bool) -> GameState {
    let s = option(s, P0, 1);
    option(&s, P0, usize::from(nonland))
}

/// Answers the "put on the bottom in any order" choice, if it is pending, in
/// the order offered.
fn order_the_bottom(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, P0, cards.clone()),
        _ => s.clone(),
    }
}

fn top_of(s: &GameState) -> Option<OracleId> {
    s.player(P0)
        .library
        .first()
        .and_then(|id| s.object(*id))
        .and_then(|o| o.card.oracle_id.clone())
}

#[test]
fn abundance_finds_the_chosen_kind_and_bottoms_the_rest() {
    let s = abundance_draw(&[BEAR_CUB, SAVANNAH_LIONS, FOREST, ISLAND]);
    let s = abundance_choose(&s, false);
    let s = order_the_bottom(&s);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the first land");
    assert_eq!(s.player(P0).library.len(), 3);
    // The revealed nonlands went to the bottom, below the untouched Island.
    assert_eq!(top_of(&s), Some(ISLAND));
}

#[test]
fn abundance_nonland_choice_skips_lands() {
    let s = abundance_draw(&[FOREST, ISLAND, BEAR_CUB]);
    let s = abundance_choose(&s, true);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn abundance_finding_nothing_puts_every_revealed_card_on_the_bottom() {
    // Ruling: no card of the chosen kind, so no card, but you order the
    // library.
    let s = abundance_draw(&[BEAR_CUB, SAVANNAH_LIONS]);
    let s = abundance_choose(&s, false);
    let s = order_the_bottom(&s);
    assert_eq!(s.player(P0).hand.len(), 0);
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn abundance_keeps_you_alive_with_an_empty_library() {
    // Ruling: the draw is replaced, so you don't lose for drawing from an
    // empty library.
    let s = abundance_draw(&[]);
    let s = abundance_choose(&s, false);
    let s = act(&s, GameAction::pass(P0));
    assert!(s.player(P0).in_game());
}

/// Arachnus Spinner: "Tap an untapped Spider you control" can tap a
/// noncreature Spider permanent (a noncreature changeling artifact).
#[test]
fn arachnus_spinner_taps_a_noncreature_spider() {
    let s = Scenario::new()
        .battlefield(P0, &[ARACHNUS_SPINNER, FIRDOCH_CORE])
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_graveyard(P0, test_web())
        .build();
    let spinner = s.find_on_battlefield(P0, &ARACHNUS_SPINNER).unwrap();
    let core = s.find_on_battlefield(P0, &FIRDOCH_CORE).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, spinner, "Arachnus Web");
    let s = activate(
        &s,
        P0,
        spinner,
        i,
        vec![Target::Object(angel)],
        Payment {
            additional: vec![AdditionalCost::Tap(vec![core])],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(s.object(core).unwrap().tapped);
    assert!(!s.object(spinner).unwrap().tapped);
}

/// Elfhame Sanctuary: "you skip your draw step this turn" -- only this turn,
/// even with two Sanctuaries (the second skips nothing more).
#[test]
fn elfhame_sanctuary_skips_only_this_turns_draw_step() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ELFHAME_SANCTUARY, ELFHAME_SANCTUARY])
        .library(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .unknown_library(P1, 4)
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    for _ in 0..12 {
        if s.pending.is_none() && s.stack.is_empty() {
            break;
        }
        s = match &s.pending {
            None => resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => {
                let c = candidates[0];
                choose(&s, P0, vec![c])
            }
            Some(_) => option(&s, P0, 1),
        };
    }
    assert_eq!(s.player(P0).hand.len(), 2, "two searched cards");
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 2, "no draw this turn");
    // Next turn: decline both searches; the draw step isn't skipped.
    let mut s = advance_until(&s, |s| {
        s.turn.number >= 4
            && s.turn.active_player == P0
            && s.turn.step == Step::Upkeep
            && !s.stack.is_empty()
    });
    while s.pending.is_some() || !s.stack.is_empty() {
        s = match &s.pending {
            None => resolve_top(&s),
            Some(_) => option(&s, P0, 0),
        };
    }
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    assert_eq!(s.player(P0).hand.len(), 3, "the draw step happens");
}

/// Ruling: if the target stops being a creature before the end step, it is
/// still destroyed (it attacked this turn).
#[test]
fn berserk_destroys_a_permanent_that_stopped_being_a_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[BERSERK, IMPRISONED_IN_THE_MOON])
        .battlefield(P0, &[BEAR_CUB, ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BERSERK,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPRISONED_IN_THE_MOON,
        vec![Target::Object(bear)],
        Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND)),
    ));
    assert!(!s.characteristics(bear).unwrap().is_creature());
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Rule 702.11e: an effect that looks for a card with hexproof finds one
/// with "hexproof from [quality]" (Knight of Grace).
#[test]
fn mwonvuli_beast_tracker_finds_hexproof_from_a_quality() {
    let s = Scenario::new()
        .hand(P0, &[MWONVULI_BEAST_TRACKER])
        .library(P0, &[KNIGHT_OF_GRACE, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_stack(&play(&s, P0, &MWONVULI_BEAST_TRACKER, vec![]));
    let knight = find_in_library(&s, P0, &KNIGHT_OF_GRACE).unwrap();
    let offered = matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { ref candidates, .. },
            ..
        }) if candidates.contains(&knight)
    );
    assert!(offered, "{:?}", s.pending);
}
