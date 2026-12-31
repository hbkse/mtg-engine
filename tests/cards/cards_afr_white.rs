//! Behaviour tests for the white Adventures in the Forgotten Realms (AFR) cards.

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

fn refused(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn counter(s: &GameState, id: ObjectId, kind: &str) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::Named(kind.into()))
}

fn phased_out(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().phased_out.is_some()
}

/// +2 Mace: equipped creature gets +2/+2.
#[test]
fn plus_two_mace_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[_2_MACE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let mace = s.find_on_battlefield(P0, &_2_MACE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, mace, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mace,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

/// Arborea Pegasus: flying; gives +1/+1 and flying.
#[test]
fn arborea_pegasus_boosts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ARBOREA_PEGASUS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARBOREA_PEGASUS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
    let peg = s.find_on_battlefield(P0, &ARBOREA_PEGASUS).unwrap();
    assert!(s.has_keyword(peg, Keyword::Flying));
}

/// Blink Dog: double strike; {3}{W} phases it out.
#[test]
fn blink_dog_phases_out() {
    let s = Scenario::new()
        .battlefield(P0, &[BLINK_DOG])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let d = s.find_on_battlefield(P0, &BLINK_DOG).unwrap();
    assert!(s.has_keyword(d, Keyword::DoubleStrike));
    let i = ability_index(&s, d, "phases out");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert!(phased_out(&s, d));
}

/// The Book of Exalted Deeds: an Angel at the end step after gaining 3 life; makes an Angel unbeatable.
#[test]
fn book_of_exalted_deeds_makes_an_angel_after_gaining_three() {
    for (gain, angel) in [(true, true), (false, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[THE_BOOK_OF_EXALTED_DEEDS, POTION_OF_HEALING])
            .mana(P0, ManaType::White, 1)
            .build();
        let potion = s.find_on_battlefield(P0, &POTION_OF_HEALING).unwrap();
        let s = if gain {
            let i = ability_index(&s, potion, "You gain 3 life");
            resolve_top(&activate(&s, P0, potion, i, vec![], Payment::from_pool()).unwrap())
        } else {
            s
        };
        let s = advance_until(&s, |n| n.turn.step == Step::End);
        let s = settle(&s);
        let angels = s
            .permanents()
            .filter(|o| o.card.name == "Angel Token")
            .count();
        assert_eq!(angels, usize::from(angel));
    }
}

#[test]
fn book_of_exalted_deeds_enlightens_an_angel() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_BOOK_OF_EXALTED_DEEDS, SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .build();
    let book = s
        .find_on_battlefield(P0, &THE_BOOK_OF_EXALTED_DEEDS)
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, book, "Exile The Book");
    assert!(
        activate(
            &s,
            P0,
            book,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            book,
            i,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counter(&s, angel, "enlightened"), 1);
    assert!(
        s.find_on_battlefield(P0, &THE_BOOK_OF_EXALTED_DEEDS)
            .is_none()
    );
    assert!(
        s.characteristics(angel)
            .unwrap()
            .abilities
            .iter()
            .any(|a| *a == Ability::Static(StaticAbility::cant_lose_nor_opponents_win()))
    );
}

/// Celestial Unicorn: grows whenever you gain life.
#[test]
fn celestial_unicorn_grows_when_you_gain_life() {
    let s = Scenario::new()
        .battlefield(P0, &[CELESTIAL_UNICORN, POTION_OF_HEALING])
        .mana(P0, ManaType::White, 1)
        .build();
    let u = s.find_on_battlefield(P0, &CELESTIAL_UNICORN).unwrap();
    let potion = s.find_on_battlefield(P0, &POTION_OF_HEALING).unwrap();
    let i = ability_index(&s, potion, "You gain 3 life");
    let s = settle(&activate(&s, P0, potion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(u), s.toughness(u)), (Some(4), Some(3)));
}

/// Cleric Class: life gain plus one; counters; reanimation.
#[test]
fn cleric_class_adds_one_to_life_gain() {
    let s = Scenario::new()
        .battlefield(P0, &[CLERIC_CLASS, POTION_OF_HEALING])
        .mana(P0, ManaType::White, 1)
        .build();
    let potion = s.find_on_battlefield(P0, &POTION_OF_HEALING).unwrap();
    let i = ability_index(&s, potion, "You gain 3 life");
    let s = settle(&activate(&s, P0, potion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn cleric_class_levels_up_to_reanimate() {
    let s = Scenario::new()
        .battlefield(P0, &[CLERIC_CLASS, GRIZZLY_BEARS])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let c = s.find_on_battlefield(P0, &CLERIC_CLASS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let l2 = ability_index(&s, c, "Level 2");
    let l3 = ability_index(&s, c, "Level 3");
    assert!(
        activate(&s, P0, c, l3, vec![], Payment::from_pool()).is_err(),
        "level 2 first"
    );
    let s = settle(&activate(&s, P0, c, l2, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, c, l3, vec![], Payment::from_pool()).unwrap());
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(
            &s,
            P0,
            vec![Target::Object(
                s.find_in_graveyard(P0, &HILL_GIANT).unwrap(),
            )],
        )
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).life, 20 + 3 + 1, "toughness 3, plus one");
    // The level 2 ability put counters on a creature for that life gain.
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let boosted = s.power(bears).unwrap() + s.power(giant).unwrap();
    assert!(boosted >= 5);
}

/// Dancing Sword: +2/+1; becomes a flying Construct when the equipped creature dies.
#[test]
fn dancing_sword_comes_alive_when_its_creature_dies() {
    for accept in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &DANCING_SWORD, P0, &GRIZZLY_BEARS)
            .hand(P1, &[SHOCK, SHOCK])
            .mana(P1, ManaType::Red, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
        let s = resolve_top(&cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            "4/3 survives one Shock"
        );
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        );
        let s = settle(&s);
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        let s = option(&s, P0, usize::from(accept));
        let s = settle(&s);
        let sword = s.find_on_battlefield(P0, &DANCING_SWORD).unwrap();
        let c = s.characteristics(sword).unwrap();
        if accept {
            assert!(c.types.contains(&CardType::Creature));
            assert!(!c.has_subtype("Equipment"));
            assert!(c.has_subtype("Construct"));
            assert_eq!((s.power(sword), s.toughness(sword)), (Some(2), Some(1)));
            assert!(s.has_keyword(sword, Keyword::Flying));
        } else {
            assert!(!c.types.contains(&CardType::Creature));
            assert!(c.has_subtype("Equipment"));
        }
    }
}

/// Dawnbringer Cleric: three modes.
#[test]
fn dawnbringer_cleric_modes() {
    let setup = || {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P1, &PACIFISM, P1, &GRIZZLY_BEARS)
            .graveyard(P1, &[SHOCK])
            .hand(P0, &[DAWNBRINGER_CLERIC])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build()
    };
    let enter = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &DAWNBRINGER_CLERIC,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = setup();
    let pac = s.find_on_battlefield(P1, &PACIFISM).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s1 = settle(&option(&enter(&s), P0, 0));
    assert_eq!(s1.player(P0).life, 22);
    let s2 = option(&enter(&s), P0, 1);
    let s2 = settle(&choose_targets(&s2, P0, vec![Target::Object(pac)]));
    assert!(s2.find_on_battlefield(P1, &PACIFISM).is_none());
    let s3 = option(&enter(&s), P0, 2);
    assert!(refused(&s3, vec![Target::Object(pac)]));
    let s3 = settle(&choose_targets(&s3, P0, vec![Target::Object(shock)]));
    assert!(s3.find_in_graveyard(P1, &SHOCK).is_none());
}

/// Devoted Paladin: the team gets +1/+1 and vigilance.
#[test]
fn devoted_paladin_pumps_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEVOTED_PALADIN])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &DEVOTED_PALADIN,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(mine), Some(3));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(s.power(theirs), Some(2));
    let p = s.find_on_battlefield(P0, &DEVOTED_PALADIN).unwrap();
    assert_eq!(s.power(p), Some(5));
}

/// Divine Smite: phases out, or exiles a black permanent.
#[test]
fn divine_smite_phases_out_or_exiles() {
    for (card, black) in [(GRIZZLY_BEARS, false), (VAMPIRE_SPAWN, true)] {
        let s = Scenario::new()
            .battlefield(P1, std::slice::from_ref(&card))
            .battlefield(P0, &[HILL_GIANT])
            .hand(P0, &[DIVINE_SMITE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let target = s.find_on_battlefield(P1, &card).unwrap();
        let mine = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &DIVINE_SMITE,
                vec![Target::Object(mine)],
                Payment::from_pool()
            )
            .is_err(),
            "an opponent's permanent"
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &DIVINE_SMITE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        if black {
            assert!(s.find_on_battlefield(P1, &card).is_none());
            assert!(
                s.exile
                    .iter()
                    .any(|id| s.object(*id).unwrap().card.name == "Vampire Spawn")
            );
        } else {
            assert!(phased_out(&s, target));
        }
    }
}

/// Dwarfhold Champion: +0/+2 while equipped.
#[test]
fn dwarfhold_champion_is_tougher_when_equipped() {
    let s = Scenario::new()
        .battlefield(P0, &[DWARFHOLD_CHAMPION])
        .attached(P0, &_2_MACE, P0, &DWARFHOLD_CHAMPION)
        .build();
    let c = s.find_on_battlefield(P0, &DWARFHOLD_CHAMPION).unwrap();
    assert_eq!(
        (s.power(c), s.toughness(c)),
        (Some(5), Some(5)),
        "3/1 +2/+2 and +0/+2"
    );
    let bare = Scenario::new()
        .battlefield(P0, &[DWARFHOLD_CHAMPION])
        .build();
    let c = bare.find_on_battlefield(P0, &DWARFHOLD_CHAMPION).unwrap();
    assert_eq!((bare.power(c), bare.toughness(c)), (Some(3), Some(1)));
}

/// Flumph: both draw when it is dealt damage.
#[test]
fn flumph_draws_for_both() {
    let s = Scenario::new()
        .battlefield(P0, &[FLUMPH])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .build();
    let f = s.find_on_battlefield(P0, &FLUMPH).unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Object(f)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
}

/// Grand Master of Flowers: becomes a 7/7 at seven loyalty; locks down a creature; finds the Monk.
#[test]
fn grand_master_of_flowers_becomes_a_dragon_god() {
    let low = Scenario::new()
        .battlefield(P0, &[GRAND_MASTER_OF_FLOWERS])
        .build();
    let g = low
        .find_on_battlefield(P0, &GRAND_MASTER_OF_FLOWERS)
        .unwrap();
    assert!(
        !low.characteristics(g)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_MASTER_OF_FLOWERS])
        .counters(P0, &GRAND_MASTER_OF_FLOWERS, CounterKind::Loyalty, 4)
        .build();
    let g = s.find_on_battlefield(P0, &GRAND_MASTER_OF_FLOWERS).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(7), Some(7)));
    assert!(s.has_keyword(g, Keyword::Flying) && s.has_keyword(g, Keyword::Indestructible));
    // Rule 205.1a: he isn't a planeswalker while he's a creature.
    let c = s.characteristics(g).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(c.subtypes, vec!["Dragon".to_string(), "God".to_string()]);
}

#[test]
fn grand_master_of_flowers_plus_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAND_MASTER_OF_FLOWERS])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .library(P0, &[FOREST, MONK_OF_THE_OPEN_HAND, PLAINS])
        .build();
    let g = s.find_on_battlefield(P0, &GRAND_MASTER_OF_FLOWERS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let first = ability_index(&s, g, "can't attack or block");
    let second = ability_index(&s, g, "Monk of the Open Hand");
    let t = activate(
        &s,
        P0,
        g,
        first,
        vec![Target::Object(angel)],
        Payment::default(),
    );
    assert!(t.is_err(), "vigilance");
    let t = settle(
        &activate(
            &s,
            P0,
            g,
            first,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let _ = t;
    let m = settle(&activate(&s, P0, g, second, vec![], Payment::default()).unwrap());
    let m = option(&m, P0, 0);
    let monk = find_in_library(&m, P0, &MONK_OF_THE_OPEN_HAND);
    let m = if m.pending.is_some() {
        choose(&m, P0, vec![monk.unwrap()])
    } else {
        m
    };
    assert!(m.find_in_hand(P0, &MONK_OF_THE_OPEN_HAND).is_some());
}

/// Guardian of Faith: flash; phases out any number of other creatures you control.
#[test]
fn guardian_of_faith_phases_out_others() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[GUARDIAN_OF_FAITH])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUARDIAN_OF_FAITH,
        vec![],
        Payment::from_pool(),
    ));
    let g = s.find_on_battlefield(P0, &GUARDIAN_OF_FAITH).unwrap();
    assert!(refused(&s, vec![Target::Object(g)]), "other creatures");
    let s = settle(&choose_targets(
        &s,
        P0,
        vec![Target::Object(bears), Target::Object(giant)],
    ));
    assert!(phased_out(&s, bears) && phased_out(&s, giant));
    assert!(!phased_out(&s, g));
}

/// Half-Elf Monk: {1}{W}, {T}: tap target creature.
#[test]
fn half_elf_monk_taps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[HALF_ELF_MONK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let m = s.find_on_battlefield(P0, &HALF_ELF_MONK).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, m, "Tap target creature");
    let mut s = s;
    s.object_mut(m).unwrap().summoning_sick = false;
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.object(bears).unwrap().tapped);
}

/// Icingdeath, Frost Tyrant: leaves a Frost Tongue Equipment that taps a creature when its bearer attacks.
#[test]
fn icingdeath_leaves_an_equipment_that_taps_defenders() {
    let s = Scenario::new()
        .battlefield(P0, &[ICINGDEATH_FROST_TYRANT, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ice = s.find_on_battlefield(P0, &ICINGDEATH_FROST_TYRANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ice)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ice)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield(P0, &ICINGDEATH_FROST_TYRANT)
            .is_none()
    );
    let tongue = s
        .permanents()
        .find(|o| o.card.name == "Icingdeath, Frost Tongue")
        .map(|o| o.id)
        .unwrap();
    assert!(
        s.characteristics(tongue)
            .unwrap()
            .supertypes
            .contains(&Supertype::Legendary)
    );
    let i = ability_index(&s, tongue, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            tongue,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(4));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = settle(&s);
    assert!(s.object(giant).unwrap().tapped);
}

/// Ingenious Smith: digs for an artifact; grows when artifacts enter, once each turn.
#[test]
fn ingenious_smith_finds_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[INGENIOUS_SMITH])
        .library(P0, &[SHOCK, SOL_RING, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let ring = find_in_library(&s, P0, &SOL_RING).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &INGENIOUS_SMITH,
        vec![],
        Payment::from_pool(),
    )));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![find_in_library(&s, P0, &SHOCK).unwrap()]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![ring]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

#[test]
fn ingenious_smith_grows_once_per_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[INGENIOUS_SMITH])
        .hand(P0, &[SOL_RING, SOL_RING])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let smith = s.find_on_battlefield(P0, &INGENIOUS_SMITH).unwrap();
    let s = settle(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(s.power(smith), Some(2));
    let s = settle(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    assert_eq!(s.power(smith), Some(2), "only once each turn");
}

/// Loyal Warhound: fetches a Plains only when an opponent controls more lands.
#[test]
fn loyal_warhound_fetches_a_plains_when_behind() {
    for (opp_lands, fetch) in [(2usize, true), (1, false)] {
        let mut b = Scenario::new()
            .battlefield(P0, &[FOREST])
            .hand(P0, &[LOYAL_WARHOUND])
            .library(P0, &[PLAINS, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Colorless, 1);
        for _ in 0..opp_lands {
            b = b.battlefield(P1, &[FOREST]);
        }
        let s = b.build();
        let s = settle(&resolve_top(&cast(
            &s,
            P0,
            &LOYAL_WARHOUND,
            vec![],
            Payment::from_pool(),
        )));
        let s = if s.pending.is_some() {
            choose(&s, P0, vec![find_in_library(&s, P0, &PLAINS).unwrap()])
        } else {
            s
        };
        let plains = s.find_on_battlefield(P0, &PLAINS);
        assert_eq!(plains.is_some(), fetch);
        if let Some(p) = plains {
            assert!(s.object(p).unwrap().tapped);
        }
    }
}

/// Minimus Containment: the enchanted permanent becomes a Treasure.
#[test]
fn minimus_containment_makes_a_treasure() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[MINIMUS_CONTAINMENT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &MINIMUS_CONTAINMENT,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "nonland only"
    );
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MINIMUS_CONTAINMENT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    )));
    let c = s.characteristics(giant).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && !c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Treasure"));
}

/// Monk of the Open Hand: grows on the second spell each turn.
#[test]
fn monk_of_the_open_hand_grows_on_the_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[MONK_OF_THE_OPEN_HAND])
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
        .build();
    let m = s.find_on_battlefield(P0, &MONK_OF_THE_OPEN_HAND).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(m), Some(1));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(m), Some(2));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(m), Some(2), "only the second");
}

/// Moon-Blessed Cleric: tutors an enchantment to the top.
#[test]
fn moon_blessed_cleric_puts_an_enchantment_on_top() {
    let s = Scenario::new()
        .hand(P0, &[MOON_BLESSED_CLERIC])
        .library(P0, &[FOREST, FOREST, PACIFISM, FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pac = find_in_library(&s, P0, &PACIFISM).unwrap();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &MOON_BLESSED_CLERIC,
        vec![],
        Payment::from_pool(),
    )));
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![pac]);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Pacifism");
}

/// Oswald Fiddlebender: trades an artifact for one that costs one more.
#[test]
fn oswald_fiddlebender_tutors_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[OSWALD_FIDDLEBENDER, SOL_RING])
        .library(P0, &[POTION_OF_HEALING, PLATE_ARMOR, SHOCK])
        .mana(P0, ManaType::White, 1)
        .build();
    let o = s.find_on_battlefield(P0, &OSWALD_FIDDLEBENDER).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let potion = find_in_library(&s, P0, &POTION_OF_HEALING).unwrap();
    let armor = find_in_library(&s, P0, &PLATE_ARMOR).unwrap();
    let i = ability_index(&s, o, "Magical Tinkering");
    let mut s = s;
    s.object_mut(o).unwrap().summoning_sick = false;
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(ring)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, o, i, vec![], pay).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![armor]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 3 is too much"
    );
    let s = choose(&s, P0, vec![potion]);
    assert!(s.find_on_battlefield(P0, &POTION_OF_HEALING).is_some());
}

/// Paladin Class: opposing spells cost more on your turn; anthem; attack trigger.
#[test]
fn paladin_class_taxes_opposing_spells_on_your_turn() {
    let mk = |active: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P0, &[PALADIN_CLASS])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build()
    };
    let on_my_turn = mk(P0);
    assert!(
        try_cast(
            &on_my_turn,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn paladin_class_levels_pump_the_team() {
    let s = Scenario::new()
        .battlefield(P0, &[PALADIN_CLASS, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let c = s.find_on_battlefield(P0, &PALADIN_CLASS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let l2 = ability_index(&s, c, "Level 2");
    let s = settle(&activate(&s, P0, c, l2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bears), Some(3));
}

#[test]
fn paladin_class_level_three_empowers_an_attacker() {
    let s = Scenario::new()
        .battlefield(P0, &[PALADIN_CLASS, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = s.find_on_battlefield(P0, &PALADIN_CLASS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let l2 = ability_index(&s, c, "Level 2");
    let l3 = ability_index(&s, c, "Level 3");
    let s = settle(&activate(&s, P0, c, l2, vec![], Payment::from_pool()).unwrap());
    let s = settle(&activate(&s, P0, c, l3, vec![], Payment::from_pool()).unwrap());
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert_eq!(
        s.power(bears),
        Some(2 + 1 + 1),
        "anthem plus one for the other attacker"
    );
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Paladin's Shield: flash, attaches when it enters.
#[test]
fn paladins_shield_attaches_on_entering() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PALADINS_SHIELD])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PALADINS_SHIELD,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(2), Some(4)));
}

/// Plate Armor: +3/+3 and ward {1}; equip costs less for each other Equipment.
#[test]
fn plate_armor_equip_costs_less_with_other_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[PLATE_ARMOR, _2_MACE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let armor = s.find_on_battlefield(P0, &PLATE_ARMOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, armor, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(5)));
    assert!(
        s.characteristics(bears)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Triggered(_)) || matches!(a, Ability::Static(_)))
    );
    let alone = Scenario::new()
        .battlefield(P0, &[PLATE_ARMOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let armor = alone.find_on_battlefield(P0, &PLATE_ARMOR).unwrap();
    let bears = alone.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        activate(
            &alone,
            P0,
            armor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Portable Hole: exiles a cheap nonland permanent until it leaves.
#[test]
fn portable_hole_exiles_a_cheap_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .hand(P0, &[PORTABLE_HOLE])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(&s, P0, &PORTABLE_HOLE, vec![], Payment::from_pool()));
    assert!(refused(&s, vec![Target::Object(giant)]));
    assert!(refused(&s, vec![Target::Object(forest)]));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

/// Potion of Healing: draws, then gains 3.
#[test]
fn potion_of_healing_draws_and_heals() {
    let s = Scenario::new()
        .hand(P0, &[POTION_OF_HEALING])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &POTION_OF_HEALING,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let potion = s.find_on_battlefield(P0, &POTION_OF_HEALING).unwrap();
    let i = ability_index(&s, potion, "You gain 3 life");
    let s = resolve_top(&activate(&s, P0, potion, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 23);
    assert!(s.find_on_battlefield(P0, &POTION_OF_HEALING).is_none());
}

/// Priest of Ancient Lore: gain 1 and draw.
#[test]
fn priest_of_ancient_lore_gains_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[PRIEST_OF_ANCIENT_LORE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &PRIEST_OF_ANCIENT_LORE,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 21);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rally Maneuver: +2/+0 and first strike; an optional second creature gets +0/+2 and lifelink.
#[test]
fn rally_maneuver_buffs_two_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[RALLY_MANEUVER, RALLY_MANEUVER])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let both = resolve_top(&cast(
        &s,
        P0,
        &RALLY_MANEUVER,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (both.power(bears), both.toughness(bears)),
        (Some(4), Some(2))
    );
    assert!(both.has_keyword(bears, Keyword::FirstStrike));
    assert_eq!(
        (both.power(giant), both.toughness(giant)),
        (Some(3), Some(5))
    );
    assert!(both.has_keyword(giant, Keyword::Lifelink));
    assert!(
        try_cast(
            &s,
            P0,
            &RALLY_MANEUVER,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "the second target is another creature"
    );
    let one = resolve_top(&cast(
        &s,
        P0,
        &RALLY_MANEUVER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(one.power(bears), Some(4));
    assert!(!one.has_keyword(giant, Keyword::Lifelink));
}

/// Steadfast Paladin: lifelink 2/2.
#[test]
fn steadfast_paladin_has_lifelink() {
    let s = Scenario::new()
        .battlefield(P0, &[STEADFAST_PALADIN])
        .build();
    let p = s.find_on_battlefield(P0, &STEADFAST_PALADIN).unwrap();
    assert!(s.has_keyword(p, Keyword::Lifelink));
    assert_eq!((s.power(p), s.toughness(p)), (Some(2), Some(2)));
}

/// Teleportation Circle: flickers one of your artifacts or creatures at the end step.
#[test]
fn teleportation_circle_blinks_at_the_end_step() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TELEPORTATION_CIRCLE, PRIEST_OF_ANCIENT_LORE, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let priest = s.find_on_battlefield(P0, &PRIEST_OF_ANCIENT_LORE).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.step == Step::End && matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert!(refused(&s, vec![Target::Object(giant)]));
    let s = choose_targets(&s, P0, vec![Target::Object(priest)]);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 21, "the Priest entered again");
}

/// White Dragon: taps a creature, which then stays tapped.
#[test]
fn white_dragon_freezes_a_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WHITE_DRAGON])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &WHITE_DRAGON, vec![], Payment::from_pool()));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.object(bears).unwrap().tapped);
}

/// You Hear Something on Watch: pump the team, or 5 damage to an attacker.
#[test]
fn you_hear_something_on_watch_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[YOU_HEAR_SOMETHING_ON_WATCH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &YOU_HEAR_SOMETHING_ON_WATCH).unwrap();
    let pump = resolve_top(&cast_mode(
        &s,
        P0,
        &YOU_HEAR_SOMETHING_ON_WATCH,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!(pump.power(bears), Some(3));
    let _ = id;
    // Damage needs an attacking creature.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[YOU_HEAR_SOMETHING_ON_WATCH])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast_mode(
            &s,
            P0,
            &YOU_HEAR_SOMETHING_ON_WATCH,
            vec![Target::Object(giant)],
            Some(1)
        )
        .is_err(),
        "not attacking"
    );
}

fn try_cast_mode(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    mode: Option<usize>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(player, card).unwrap();
    apply(
        s,
        GameAction::cast(player, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .mode(mode)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// You're Ambushed on the Road: bounce your creature, or +1/+3.
#[test]
fn youre_ambushed_on_the_road_modes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[YOURE_AMBUSHED_ON_THE_ROAD])
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast_mode(
            &s,
            P0,
            &YOURE_AMBUSHED_ON_THE_ROAD,
            vec![Target::Object(giant)],
            Some(0)
        )
        .is_err(),
        "bounce your own creature only"
    );
    let bounced = resolve_top(
        &try_cast_mode(
            &s,
            P0,
            &YOURE_AMBUSHED_ON_THE_ROAD,
            vec![Target::Object(bears)],
            Some(0),
        )
        .unwrap(),
    );
    assert!(bounced.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let pumped = resolve_top(
        &try_cast_mode(
            &s,
            P0,
            &YOURE_AMBUSHED_ON_THE_ROAD,
            vec![Target::Object(giant)],
            Some(1),
        )
        .unwrap(),
    );
    assert_eq!(
        (pumped.power(giant), pumped.toughness(giant)),
        (Some(4), Some(6))
    );
}

use mtg_engine::mechanics::dungeon::LOST_MINE_OF_PHANDELVER;

/// Chooses Lost Mine of Phandelver if a dungeon is asked for.
fn lost_mine(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseDungeon { options, .. },
            ..
        }) => {
            let i = options
                .iter()
                .position(|d| *d == LOST_MINE_OF_PHANDELVER)
                .unwrap();
            option(s, P0, i)
        }
        _ => s.clone(),
    }
}

// ----- Veteran Dungeoneer ----------------------------------------------------------------

/// Veteran Dungeoneer: entering ventures into the dungeon; the dungeon is
/// chosen and Cave Entrance's scry triggers.
#[test]
fn veteran_dungeoneer_ventures_as_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[VETERAN_DUNGEONEER])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VETERAN_DUNGEONEER,
        vec![],
        Payment::from_pool(),
    ));
    let s = lost_mine(&resolve_top(&s));
    let view = queries::dungeon_view(&s, P0).expect("a dungeon");
    assert_eq!(view.name, "Lost Mine of Phandelver");
    assert_eq!(view.room, 0);
    assert_eq!(view.rooms[0].name, "Cave Entrance");
    assert_eq!(s.stack.len(), 1, "Cave Entrance");
}

// ----- Gloom Stalker ---------------------------------------------------------------------

/// Gloom Stalker: double strike once its controller has completed a
/// dungeon.
#[test]
fn gloom_stalker_has_double_strike_after_a_dungeon() {
    let s = Scenario::new().battlefield(P0, &[GLOOM_STALKER]).build();
    let stalker = s.find_on_battlefield(P0, &GLOOM_STALKER).unwrap();
    assert!(!s.has_keyword(stalker, Keyword::DoubleStrike));
    let mut done = s.clone();
    done.player_mut(P0)
        .completed_dungeons
        .push(LOST_MINE_OF_PHANDELVER);
    assert!(done.has_keyword(stalker, Keyword::DoubleStrike));
}

// ----- Keen-Eared Sentry -----------------------------------------------------------------

/// Keen-Eared Sentry: its controller has hexproof; an opponent ventures
/// only once each turn.
#[test]
fn keen_eared_sentry_limits_opponents_ventures() {
    let venture = || {
        CardDefinition::sorcery(OracleId::new("test-venture"), "Test Venture", "{0}")
            .spell(vec![], Effect::venture())
    };
    let s = Scenario::new()
        .battlefield(P1, &[KEEN_EARED_SENTRY])
        .card_in_hand(P0, venture())
        .card_in_hand(P0, venture())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bolt = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], Payment::from_pool()).is_err());
    let go = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Venture").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = keep_all(&resolve_top(&lost_mine(&go(&s))));
    let s = go(&s);
    assert!(s.pending.is_none(), "no fork to choose: no second venture");
    assert_eq!(queries::dungeon_view(&s, P0).unwrap().room, 0);
}

// ----- Dragon's Disciple -----------------------------------------------------------------

/// Dragon's Disciple: revealing a Dragon card, or controlling a Dragon,
/// gives it one +1/+1 counter; both still give one.
#[test]
fn dragons_disciple_reveals_a_dragon_for_a_counter() {
    let counters = |s: &GameState| {
        let me = s.find_on_battlefield(P0, &DRAGONS_DISCIPLE).unwrap();
        s.object(me).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    let cast_it = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &DRAGONS_DISCIPLE,
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = Scenario::new()
        .hand(P0, &[DRAGONS_DISCIPLE, SHIVAN_DRAGON])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_it(&s);
    let dragon = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    assert_eq!(counters(&choose(&s, P0, vec![dragon])), 1, "revealed");
    assert_eq!(counters(&choose(&s, P0, vec![])), 0, "not revealed");
    let both = Scenario::new()
        .battlefield(P0, &[SHIVAN_DRAGON])
        .hand(P0, &[DRAGONS_DISCIPLE, SHIVAN_DRAGON])
        .mana(P0, ManaType::White, 2)
        .build();
    let both = cast_it(&both);
    let dragon = both.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    assert_eq!(counters(&choose(&both, P0, vec![dragon])), 1, "one counter");
}

// ----- Venture cards: Cloister Gargoyle, Delver's Torch, Nadaar, Planar Ally, Ranger's Hawk

/// Resolves the stack, choosing Lost Mine of Phandelver when a dungeon is
/// asked for and keeping the whole scry; stops at any other decision.
fn settle_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    loop {
        match &s.pending {
            None if s.stack.is_empty() => return s,
            None => s = resolve_top(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseDungeon { .. },
                ..
            }) => s = lost_mine(&s),
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { .. },
                ..
            }) => s = keep_all(&s),
            Some(_) => return s,
        }
    }
}

fn room(s: &GameState) -> Option<u32> {
    queries::dungeon_view(s, P0).map(|v| v.room)
}

fn completed(s: &GameState) -> GameState {
    let mut done = s.clone();
    done.player_mut(P0)
        .completed_dungeons
        .push(LOST_MINE_OF_PHANDELVER);
    done
}

/// Cloister Gargoyle: ventures as it enters; 3/0 more and flying once a
/// dungeon is completed.
#[test]
fn cloister_gargoyle_ventures_and_grows_after_a_dungeon() {
    let s = Scenario::new()
        .hand(P0, &[CLOISTER_GARGOYLE])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &CLOISTER_GARGOYLE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(room(&s), Some(0));
    let g = s.find_on_battlefield(P0, &CLOISTER_GARGOYLE).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(0), Some(4)));
    assert!(!s.has_keyword(g, Keyword::Flying));
    let done = completed(&s);
    assert_eq!((done.power(g), done.toughness(g)), (Some(3), Some(4)));
    assert!(done.has_keyword(g, Keyword::Flying));
}

/// Delver's Torch: equipped creature gets +1/+1 (equip {3}, a creature you
/// control only).
#[test]
fn delvers_torch_equips_for_three() {
    let s = Scenario::new()
        .battlefield(P0, &[DELVERS_TORCH, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let torch = s.find_on_battlefield(P0, &DELVERS_TORCH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, torch, "Equip");
    assert!(
        activate(
            &s,
            P0,
            torch,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            torch,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

/// Delver's Torch: the equipped creature's attack ventures, another
/// creature's doesn't.
#[test]
fn delvers_torch_ventures_when_the_equipped_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &DELVERS_TORCH, P0, &GRIZZLY_BEARS)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let after = settle_stack(&attack(&s, P0, &[giant], P1));
    assert_eq!(room(&after), None, "unequipped attacker");
    let after = settle_stack(&attack(&s, P0, &[bears], P1));
    assert_eq!(room(&after), Some(0));
}

/// Nadaar: ventures as it enters; the others get +1/+1 only after a
/// dungeon is completed, and only the ones its controller has.
#[test]
fn nadaar_ventures_entering_and_empowers_others_after_a_dungeon() {
    let s = Scenario::new()
        .hand(P0, &[NADAAR_SELFLESS_PALADIN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle_stack(&cast(
        &s,
        P0,
        &NADAAR_SELFLESS_PALADIN,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(room(&s), Some(0), "entering");
    let nadaar = s.find_on_battlefield(P0, &NADAAR_SELFLESS_PALADIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert_eq!(s.power(bears), Some(2));
    let done = completed(&s);
    assert_eq!(done.power(bears), Some(3));
    assert_eq!(done.power(nadaar), Some(3), "not itself");
    assert_eq!(done.power(giant), Some(3), "not the opponent's");
}

/// Nadaar: attacking ventures.
#[test]
fn nadaar_ventures_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NADAAR_SELFLESS_PALADIN])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let nadaar = s.find_on_battlefield(P0, &NADAAR_SELFLESS_PALADIN).unwrap();
    let s = settle_stack(&attack(&s, P0, &[nadaar], P1));
    assert_eq!(room(&s), Some(0));
}

/// Planar Ally: attacking ventures.
#[test]
fn planar_ally_ventures_when_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PLANAR_ALLY])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let ally = s.find_on_battlefield(P0, &PLANAR_ALLY).unwrap();
    assert!(s.has_keyword(ally, Keyword::Flying));
    let s = settle_stack(&attack(&s, P0, &[ally], P1));
    assert_eq!(room(&s), Some(0));
}

/// Ranger's Hawk: taps itself and another untapped creature to venture, at
/// sorcery speed only.
#[test]
fn rangers_hawk_taps_another_creature_to_venture() {
    let alone = Scenario::new()
        .battlefield(P0, &[RANGERS_HAWK])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let hawk = alone.find_on_battlefield(P0, &RANGERS_HAWK).unwrap();
    let i = ability_index(&alone, hawk, "Venture");
    assert!(
        activate(&alone, P0, hawk, i, vec![], Payment::from_pool()).is_err(),
        "no other creature"
    );
    let build = |step: Step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[RANGERS_HAWK, GRIZZLY_BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let s = build(Step::PrecombatMain);
    let hawk = s.find_on_battlefield(P0, &RANGERS_HAWK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::from_pool()
    };
    let busy = build(Step::BeginningOfCombat);
    assert!(
        activate(&busy, P0, hawk, i, vec![], payment.clone()).is_err(),
        "sorcery speed"
    );
    let selfpay = Payment {
        additional: vec![AdditionalCost::Tap(vec![hawk])],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, hawk, i, vec![], selfpay).is_err(),
        "another creature"
    );
    let s = settle_stack(&activate(&s, P0, hawk, i, vec![], payment).unwrap());
    assert_eq!(room(&s), Some(0));
    assert!(s.object(hawk).unwrap().tapped);
    assert!(s.object(bears).unwrap().tapped);
}
