//! Behaviour tests for the multicolored Zendikar Rising (ZNR) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::queries;
use mtg_engine::*;

/// Yasharn, Implacable Earth: "When Yasharn enters, search your library
/// for a basic Forest card and a basic Plains card, reveal those cards,
/// put them into your hand, then shuffle." (rule 701.23h: one of each)
#[test]
fn yasharn_fetches_a_forest_and_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[YASHARN_IMPLACABLE_EARTH])
        .library(P0, &[FOREST, FOREST, PLAINS, ISLAND])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &YASHARN_IMPLACABLE_EARTH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let two_forests = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: forests.clone(),
        },
        &ApplyFlags::NONE,
    );
    assert!(two_forests.is_err(), "one Forest and one Plains");
    let s = choose(&s, P0, vec![forests[0], plains]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

/// Yasharn: "Players can't pay life or sacrifice nonland permanents to
/// cast spells or activate abilities." (rules 101.2, 119.4b; mana
/// abilities too: a Treasure can't be sacrificed for mana)
#[test]
fn yasharn_stops_life_and_nonland_sacrifice_costs() {
    let treasure = CardDefinition::artifact(OracleId::new("test-treasure"), "Test Treasure", "{0}")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                restriction: None,
                rider: None,
                persistent: false,
            },
        ));
    let s = Scenario::new()
        .battlefield(P0, &[YASHARN_IMPLACABLE_EARTH])
        .permanent(P0, treasure)
        .build();
    let t = s.find_on_battlefield_named(P0, "Test Treasure").unwrap();
    assert!(activate(&s, P0, t, 0, vec![], Payment::default()).is_err());
    // Without Yasharn it works.
    let s = Scenario::new()
        .permanent(
            P0,
            CardDefinition::artifact(OracleId::new("test-treasure"), "Test Treasure", "{0}")
                .with_ability(Ability::mana_ability(
                    vec![Cost::Tap, Cost::SacrificeThis],
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                        restriction: None,
                        rider: None,
                        persistent: false,
                    },
                )),
        )
        .build();
    let t = s.find_on_battlefield_named(P0, "Test Treasure").unwrap();
    assert!(activate(&s, P0, t, 0, vec![], Payment::default()).is_ok());
}

// ----- Multicolored creatures, planeswalkers and party cards ------------------------------------

fn kicked_pool() -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::from_pool()
    }
}

/// Attacks P1 with `attackers` from P0's declare-attackers step and returns
/// the state with the attack triggers on the stack.
fn attack_with(s: &GameState, attackers: &[ObjectId]) -> GameState {
    attack(s, P0, attackers, P1)
}

fn count(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

/// Akiri: attacking a player with an equipped creature draws a card.
#[test]
fn akiri_draws_when_an_equipped_creature_attacks() {
    for (equipped, drawn) in [(true, 1), (false, 0)] {
        let mut b = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .library(P0, &[FOREST, FOREST]);
        b = if equipped {
            b.attached(P0, &UTILITY_KNIFE, P0, &GRIZZLY_BEARS)
        } else {
            b.battlefield(P0, &[UTILITY_KNIFE])
        };
        let s = b.battlefield(P0, &[AKIRI_FEARLESS_VOYAGER]).build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let hand = s.player(P0).hand.len();
        let s = attack_with(&s, &[bears]);
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.player(P0).hand.len(),
            hand + drawn,
            "equipped: {equipped}"
        );
    }
}

/// Akiri: "{W}: You may unattach an Equipment from a creature you control.
/// If you do, tap that creature and it gains indestructible until end of turn."
#[test]
fn akiri_unattaches_taps_and_protects() {
    let s = Scenario::new()
        .battlefield(P0, &[AKIRI_FEARLESS_VOYAGER, GRIZZLY_BEARS])
        .attached(P0, &UTILITY_KNIFE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 2)
        .build();
    let akiri = s.find_on_battlefield(P0, &AKIRI_FEARLESS_VOYAGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let knife = s.find_on_battlefield(P0, &UTILITY_KNIFE).unwrap();
    let i = ability_index(&s, akiri, "unattach");
    // Declined: nothing changes.
    let declined = resolve_top(&activate(&s, P0, akiri, i, vec![], Payment::from_pool()).unwrap());
    let declined = option(&declined, P0, 0);
    assert!(!declined.object(bears).unwrap().tapped);
    assert_eq!(declined.object(knife).unwrap().attached_to, Some(bears));
    // Accepted.
    let s = resolve_top(&activate(&s, P0, akiri, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    // The only Equipment is chosen for you.
    assert!(s.pending.is_none());
    assert_eq!(s.object(knife).unwrap().attached_to, None);
    assert!(s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Indestructible));
}

/// Brushfire Elemental: can't be blocked by power 2 or less; landfall +2/+2.
#[test]
fn brushfire_elemental_evades_small_blockers_and_grows_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[BRUSHFIRE_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FOREST])
        .build();
    let b = s.find_on_battlefield(P0, &BRUSHFIRE_ELEMENTAL).unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(3)));
    let s = Scenario::new()
        .active_player(P0)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BRUSHFIRE_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let b = s.find_on_battlefield(P0, &BRUSHFIRE_ELEMENTAL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack_with(&s, &[b]);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: b,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err(), "power 2 can't block it");
}

/// Cleric of Life's Bond: another Cleric entering gains 1 life, and the first
/// life gain each turn puts a +1/+1 counter on it.
#[test]
fn cleric_of_lifes_bond_gains_and_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[CLERIC_OF_LIFES_BOND])
        .hand(P0, &[STONEWORK_PACKBEAST])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let c = s.find_on_battlefield(P0, &CLERIC_OF_LIFES_BOND).unwrap();
    let life = s.player(P0).life;
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONEWORK_PACKBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 1);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.power(c), Some(3));
}

/// Grakmaw: three counters on entering; another creature with a counter dying
/// adds one; dying makes a Hydra of that size.
#[test]
fn grakmaw_enters_with_counters_and_leaves_a_hydra() {
    let s = Scenario::new()
        .hand(P0, &[GRAKMAW_SKYCLAVE_RAVAGER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GRAKMAW_SKYCLAVE_RAVAGER,
        vec![],
        Payment::from_pool(),
    ));
    let g = s
        .find_on_battlefield(P0, &GRAKMAW_SKYCLAVE_RAVAGER)
        .unwrap();
    assert_eq!(s.power(g), Some(3));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRAKMAW_SKYCLAVE_RAVAGER])
        .counters(
            P0,
            &GRAKMAW_SKYCLAVE_RAVAGER,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let g = s
        .find_on_battlefield(P0, &GRAKMAW_SKYCLAVE_RAVAGER)
        .unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(g)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P0, &GRAKMAW_SKYCLAVE_RAVAGER)
            .is_none()
    );
    let s = resolve_top(&s);
    let hydra = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Hydra Token")
        .map(|o| o.id)
        .expect("a Hydra");
    assert_eq!(s.power(hydra), Some(3));
}

#[test]
fn grakmaw_grows_when_a_creature_with_a_counter_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(
            P0,
            &[GRAKMAW_SKYCLAVE_RAVAGER, GRIZZLY_BEARS, GRIZZLY_BEARS],
        )
        .counters(
            P0,
            &GRAKMAW_SKYCLAVE_RAVAGER,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let g = s
        .find_on_battlefield(P0, &GRAKMAW_SKYCLAVE_RAVAGER)
        .unwrap();
    let bears = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    // Without a counter on the Bear that dies, nothing happens.
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(g), Some(3));
    // The other Bear carries a counter (a 3/3 at the time of dying is 2/2 + 1).
    let s2 = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[GRAKMAW_SKYCLAVE_RAVAGER, GRIZZLY_BEARS])
        .counters(
            P0,
            &GRAKMAW_SKYCLAVE_RAVAGER,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let g2 = s2
        .find_on_battlefield(P0, &GRAKMAW_SKYCLAVE_RAVAGER)
        .unwrap();
    let b2 = s2.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s2 = resolve_top(&cast(
        &s2,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(b2)],
        Payment::from_pool(),
    ));
    let s2 = if s2.stack.is_empty() {
        s2
    } else {
        resolve_top(&s2)
    };
    assert_eq!(s2.power(g2), Some(4));
}

/// Kargan Warleader: other Warriors you control get +1/+1.
#[test]
fn kargan_warleader_pumps_other_warriors_only() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER, PAIRED_TACTICIAN, GRIZZLY_BEARS])
        .battlefield(P1, &[PAIRED_TACTICIAN])
        .build();
    let k = s.find_on_battlefield(P0, &KARGAN_WARLEADER).unwrap();
    let mine = s.find_on_battlefield(P0, &PAIRED_TACTICIAN).unwrap();
    let theirs = s.find_on_battlefield(P1, &PAIRED_TACTICIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(k), Some(3));
    assert_eq!(s.power(mine), Some(s.power(theirs).unwrap() + 1));
    assert_eq!(s.power(bears), Some(2));
}

/// Lullmage's Familiar: {G} or {U}; casting a kicked spell gains 2 life.
#[test]
fn lullmages_familiar_gains_life_for_kicked_spells_only() {
    let s = Scenario::new()
        .battlefield(P0, &[LULLMAGES_FAMILIAR])
        .hand(P0, &[SKYCLAVE_RELIC, SPARE_SUPPLIES])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let life = s.player(P0).life;
    let s = cast(&s, P0, &SPARE_SUPPLIES, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).life, life, "not kicked");
    let s = Scenario::new()
        .battlefield(P0, &[LULLMAGES_FAMILIAR])
        .hand(P0, &[SKYCLAVE_RELIC])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &SKYCLAVE_RELIC, vec![], kicked_pool()));
    assert_eq!(s.player(P0).life, life + 2);
    let f = s.find_on_battlefield(P0, &LULLMAGES_FAMILIAR).unwrap();
    assert_eq!(s.mana_choices(f, 0).len(), 2);
}

/// Moss-Pit Skeleton: kicked it enters with three counters.
#[test]
fn moss_pit_skeleton_kicked_enters_with_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[MOSS_PIT_SKELETON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &MOSS_PIT_SKELETON, vec![], kicked_pool()));
    let sk = s.find_on_battlefield(P0, &MOSS_PIT_SKELETON).unwrap();
    assert_eq!(s.power(sk), Some(5));
    let s = Scenario::new()
        .hand(P0, &[MOSS_PIT_SKELETON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOSS_PIT_SKELETON,
        vec![],
        Payment::from_pool(),
    ));
    let sk = s.find_on_battlefield(P0, &MOSS_PIT_SKELETON).unwrap();
    assert_eq!(s.power(sk), Some(2));
}

/// Moss-Pit Skeleton: from the graveyard, counters put on your creature may put it on top of your library.
#[test]
fn moss_pit_skeleton_returns_to_the_library_top_from_the_graveyard() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[CLERIC_OF_LIFES_BOND])
            .graveyard(P0, &[MOSS_PIT_SKELETON])
            .hand(P0, &[STONEWORK_PACKBEAST])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Colorless, 5)
            .build()
    };
    let s = build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STONEWORK_PACKBEAST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(
        matches!(s.pending, Some(Decision::EffectChoice { .. })),
        "{:?}",
        s.pending
    );
    let yes = option(&s, P0, 1);
    assert!(s.find_in_graveyard(P0, &MOSS_PIT_SKELETON).is_some());
    assert!(yes.find_in_graveyard(P0, &MOSS_PIT_SKELETON).is_none());
    let top = yes.player(P0).library[0];
    assert_eq!(yes.object(top).unwrap().card.name, "Moss-Pit Skeleton");
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &MOSS_PIT_SKELETON).is_some());
}

/// Murasa Rootgrazer: puts a basic land from hand onto the battlefield, or bounces one.
#[test]
fn murasa_rootgrazer_puts_a_basic_land_from_hand() {
    let s = Scenario::new()
        .battlefield(P0, &[MURASA_ROOTGRAZER])
        .hand(P0, &[FOREST, THRONE_OF_MAKINDI])
        .build();
    let m = s.find_on_battlefield(P0, &MURASA_ROOTGRAZER).unwrap();
    let i = ability_index(&s, m, "from your hand");
    let s = resolve_top(&activate(&s, P0, m, i, vec![], Payment::default()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST);
    let throne = s.find_in_hand(P0, &THRONE_OF_MAKINDI).unwrap();
    // Only the basic land is offered.
    let s = choose(&s, P0, forest.map(|f| vec![f]).unwrap_or_default());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &THRONE_OF_MAKINDI).is_some());
    let _ = throne;
}

#[test]
fn murasa_rootgrazer_bounces_only_a_basic_land_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[MURASA_ROOTGRAZER, FOREST, THRONE_OF_MAKINDI])
        .battlefield(P1, &[FOREST])
        .build();
    let m = s.find_on_battlefield(P0, &MURASA_ROOTGRAZER).unwrap();
    let i = ability_index(&s, m, "Return target basic land");
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let throne = s.find_on_battlefield(P0, &THRONE_OF_MAKINDI).unwrap();
    let theirs = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(throne)],
            Payment::default()
        )
        .is_err()
    );
    assert!(
        activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(theirs)],
            Payment::default()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            m,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Nahiri, Heir of the Ancients: +1 makes a Kor Warrior and may attach an Equipment.
#[test]
fn nahiri_plus_one_makes_a_warrior_and_attaches_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_HEIR_OF_THE_ANCIENTS, UTILITY_KNIFE])
        .build();
    let n = s
        .find_on_battlefield(P0, &NAHIRI_HEIR_OF_THE_ANCIENTS)
        .unwrap();
    let knife = s.find_on_battlefield(P0, &UTILITY_KNIFE).unwrap();
    let i = ability_index(&s, n, "Kor Warrior");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    let s = choose(&s, P0, vec![knife]);
    let warrior = s
        .permanents()
        .find(|o| o.card.name == "Kor Warrior Token")
        .map(|o| o.id)
        .unwrap();
    assert_eq!(s.object(knife).unwrap().attached_to, Some(warrior));
    assert_eq!(loyalty(&s, n), 5);
}

/// Nahiri: -2 takes a Warrior or Equipment from the top six; -3 deals twice the Equipment count.
#[test]
fn nahiri_minus_two_finds_a_warrior_or_equipment() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_HEIR_OF_THE_ANCIENTS])
        .library(
            P0,
            &[
                FOREST,
                GRIZZLY_BEARS,
                PAIRED_TACTICIAN,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .build();
    let n = s
        .find_on_battlefield(P0, &NAHIRI_HEIR_OF_THE_ANCIENTS)
        .unwrap();
    let i = ability_index(&s, n, "Look at the top six");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    let warrior = find_in_library(&s, P0, &PAIRED_TACTICIAN).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![warrior]);
    assert!(s.find_in_hand(P0, &PAIRED_TACTICIAN).is_some());
    assert_eq!(loyalty(&s, n), 2);
}

#[test]
fn nahiri_minus_three_deals_twice_the_equipment_count() {
    let s = Scenario::new()
        .battlefield(P0, &[NAHIRI_HEIR_OF_THE_ANCIENTS, UTILITY_KNIFE, RELIC_AXE])
        .battlefield(P1, &[STONEWORK_PACKBEAST, GRIZZLY_BEARS])
        .build();
    let n = s
        .find_on_battlefield(P0, &NAHIRI_HEIR_OF_THE_ANCIENTS)
        .unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, n, "twice the number of Equipment");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(loyalty(&s, n), 1);
}

/// Nissa of Shadowed Boughs: landfall loyalty; +1 animates a land; -5 reanimates.
#[test]
fn nissa_gains_loyalty_on_landfall_and_animates_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_OF_SHADOWED_BOUGHS, FOREST])
        .hand(P0, &[FOREST])
        .build();
    let n = s
        .find_on_battlefield(P0, &NISSA_OF_SHADOWED_BOUGHS)
        .unwrap();
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!(loyalty(&s, n), 5);
    let forest = s.find_all_on_battlefield(P0, &FOREST)[0];
    let i = ability_index(&s, n, "Untap target land");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![Target::Object(forest)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.has_keyword(forest, Keyword::Menace));
}

#[test]
fn nissa_minus_five_puts_a_creature_in_with_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_OF_SHADOWED_BOUGHS, FOREST, FOREST, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS, STONEWORK_PACKBEAST])
        .counters(P0, &NISSA_OF_SHADOWED_BOUGHS, CounterKind::Loyalty, 3)
        .build();
    let n = s
        .find_on_battlefield(P0, &NISSA_OF_SHADOWED_BOUGHS)
        .unwrap();
    let i = ability_index(&s, n, "creature card with mana value");
    let s = resolve_top(&activate(&s, P0, n, i, vec![], Payment::default()).unwrap());
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(b), Some(4));
}

/// Omnath, Locus of Creation: the first three landfall triggers each turn do different things.
#[test]
fn omnath_runs_through_its_three_landfall_stages() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                OMNATH_LOCUS_OF_CREATION,
                MURASA_ROOTGRAZER,
                MURASA_ROOTGRAZER,
            ],
        )
        .battlefield(P1, &[STONEWORK_PACKBEAST])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let life = s.player(P0).life;
    let opp = s.player(P1).life;
    let grazers = s.find_all_on_battlefield(P0, &MURASA_ROOTGRAZER);
    let put = |s: &GameState, g: ObjectId| {
        let i = ability_index(s, g, "from your hand");
        let s = resolve_top(&activate(s, P0, g, i, vec![], Payment::default()).unwrap());
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![forest]);
        resolve_top(&s)
    };
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, life + 4, "first");
    let s = put(&s, grazers[0]);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1, "second");
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P1).life, opp);
    let s = put(&s, grazers[1]);
    assert_eq!(s.player(P1).life, opp - 4, "third");
}

/// Omnath: draws when it enters.
#[test]
fn omnath_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[OMNATH_LOCUS_OF_CREATION])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &OMNATH_LOCUS_OF_CREATION,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Orah, Skyclave Hierophant: lifelink; a dying Cleric returns a Cleric of lesser mana value.
#[test]
fn orah_returns_a_lesser_cleric_when_a_cleric_dies() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ORAH_SKYCLAVE_HIEROPHANT])
        .graveyard(P0, &[CLERIC_OF_LIFES_BOND, GRIZZLY_BEARS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let orah = s
        .find_on_battlefield(P0, &ORAH_SKYCLAVE_HIEROPHANT)
        .unwrap();
    assert!(s.has_keyword(orah, Keyword::Lifelink));
    let cleric = s.find_in_graveyard(P0, &CLERIC_OF_LIFES_BOND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(orah)],
        Payment::from_pool(),
    ));
    // 3 damage kills the 3/3.
    assert!(
        s.find_on_battlefield(P0, &ORAH_SKYCLAVE_HIEROPHANT)
            .is_none()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cleric)]);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CLERIC_OF_LIFES_BOND).is_some());
    assert!(
        s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some(),
        "not a Cleric"
    );
}

#[test]
fn orah_refuses_a_cleric_of_equal_or_greater_mana_value() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CLERIC_OF_LIFES_BOND, ORAH_SKYCLAVE_HIEROPHANT])
        .graveyard(P0, &[CLERIC_OF_LIFES_BOND])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let c = s.find_on_battlefield(P0, &CLERIC_OF_LIFES_BOND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(c)],
        Payment::from_pool(),
    ));
    // Mana value 2 is not less than 2: no legal target, the trigger is removed.
    assert!(s.stack.is_empty(), "{:?}", s.stack);
}

/// Phylath, World Sculptor: a Plant per basic land; landfall puts four counters on a Plant.
#[test]
fn phylath_makes_plants_and_grows_one_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, FOREST, THRONE_OF_MAKINDI])
        .hand(P0, &[PHYLATH_WORLD_SCULPTOR, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PHYLATH_WORLD_SCULPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(count(&s, P0, "Plant Token"), 2);
    let s = play_land(&s, P0, &FOREST);
    let plant = s
        .permanents()
        .find(|o| o.card.name == "Plant Token")
        .map(|o| o.id)
        .unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(plant)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(plant), Some(4));
}

/// Soaring Thought-Thief: Rogues get +1/+0 while an opponent has eight cards in their graveyard;
/// attacking with Rogues mills each opponent two.
#[test]
fn soaring_thought_thief_pumps_rogues_with_a_full_graveyard() {
    let full = Scenario::new()
        .battlefield(P0, &[SOARING_THOUGHT_THIEF])
        .graveyard(P1, &[FOREST; 8])
        .build();
    let few = Scenario::new()
        .battlefield(P0, &[SOARING_THOUGHT_THIEF])
        .graveyard(P1, &[FOREST; 7])
        .build();
    let t = full
        .find_on_battlefield(P0, &SOARING_THOUGHT_THIEF)
        .unwrap();
    assert_eq!(full.power(t), Some(2));
    let t = few.find_on_battlefield(P0, &SOARING_THOUGHT_THIEF).unwrap();
    assert_eq!(few.power(t), Some(1));
}

#[test]
fn soaring_thought_thief_mills_when_rogues_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOARING_THOUGHT_THIEF, GRIZZLY_BEARS])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let t = s.find_on_battlefield(P0, &SOARING_THOUGHT_THIEF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let no_rogue = attack_with(&s, &[bears]);
    assert!(no_rogue.stack.is_empty());
    let s = resolve_top(&attack_with(&s, &[t]));
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Umara Mystic: instants, sorceries and Wizards give +2/+0; other spells don't.
#[test]
fn umara_mystic_pumps_on_instants_and_wizards() {
    let s = Scenario::new()
        .battlefield(P0, &[UMARA_MYSTIC])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let u = s.find_on_battlefield(P0, &UMARA_MYSTIC).unwrap();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.power(u), Some(3));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.power(u), Some(3), "a Bear is no Wizard");
}

/// Verazol, the Split Current: a counter for each mana spent; a kicked spell may be copied for two counters.
#[test]
fn verazol_enters_with_counters_for_the_mana_spent() {
    let s = Scenario::new()
        .hand(P0, &[VERAZOL_THE_SPLIT_CURRENT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &VERAZOL_THE_SPLIT_CURRENT,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let v = s
        .find_on_battlefield(P0, &VERAZOL_THE_SPLIT_CURRENT)
        .unwrap();
    assert_eq!(s.power(v), Some(4));
}

#[test]
fn verazol_copies_a_kicked_spell_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[VERAZOL_THE_SPLIT_CURRENT])
        .counters(
            P0,
            &VERAZOL_THE_SPLIT_CURRENT,
            CounterKind::PlusOnePlusOne,
            3,
        )
        .hand(P0, &[SKYCLAVE_RELIC])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let v = s
        .find_on_battlefield(P0, &VERAZOL_THE_SPLIT_CURRENT)
        .unwrap();
    let cast_it = resolve_top(&cast(&s, P0, &SKYCLAVE_RELIC, vec![], kicked_pool()));
    let declined = option(&cast_it, P0, 0);
    assert_eq!(declined.power(v), Some(3));
    let s = option(&cast_it, P0, 1);
    assert_eq!(s.power(v), Some(1));
    let s = resolve_top(&resolve_top(&s));
    assert!(
        count(&s, P0, "Skyclave Relic") >= 2,
        "the copy resolved too"
    );
}

/// Zareth San, the Trickster: flash; from hand, returning an unblocked Rogue puts it in attacking.
#[test]
fn zareth_san_comes_in_attacking_from_hand() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SOARING_THOUGHT_THIEF, ISLAND, SWAMP, FOREST, FOREST])
        .hand(P0, &[ZARETH_SAN_THE_TRICKSTER])
        .build();
    let lands: Vec<ObjectId> = [ISLAND, SWAMP, FOREST]
        .iter()
        .flat_map(|l| s.find_all_on_battlefield(P0, l))
        .collect();
    let rogue = s.find_on_battlefield(P0, &SOARING_THOUGHT_THIEF).unwrap();
    let z = s.find_in_hand(P0, &ZARETH_SAN_THE_TRICKSTER).unwrap();
    let s = attack(&s, P0, &[rogue], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
            || s.turn.step == Step::DeclareBlockers
    });
    let s = if matches!(s.pending, Some(Decision::DeclareBlockers { .. })) {
        act(&s, GameAction::declare_blockers(P1, vec![]).build())
    } else {
        s
    };
    let i = ability_index(&s, z, "Put this card from your hand");
    let pay = Payment {
        additional: vec![AdditionalCost::Return(rogue)],
        ..Payment::tap(&lands)
    };
    let s = resolve_top(&activate(&s, P0, z, i, vec![], pay).unwrap());
    let zareth = s
        .find_on_battlefield(P0, &ZARETH_SAN_THE_TRICKSTER)
        .unwrap();
    assert!(s.object(zareth).unwrap().tapped);
    assert!(s.find_in_hand(P0, &SOARING_THOUGHT_THIEF).is_some());
    assert!(s.object(zareth).unwrap().is_attacking());
}

/// Zareth San: it can't be used from the battlefield.
#[test]
fn zareth_san_ability_works_only_from_hand() {
    let s = Scenario::new()
        .step(Step::DeclareBlockers)
        .battlefield(P0, &[ZARETH_SAN_THE_TRICKSTER, SOARING_THOUGHT_THIEF])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let z = s
        .find_on_battlefield(P0, &ZARETH_SAN_THE_TRICKSTER)
        .unwrap();
    let rogue = s.find_on_battlefield(P0, &SOARING_THOUGHT_THIEF).unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Return(rogue)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, z, 0, vec![], pay).is_err());
}

/// Zareth San: combat damage to a player may take a permanent card from their graveyard.
#[test]
fn zareth_san_steals_a_permanent_card_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ZARETH_SAN_THE_TRICKSTER])
        .graveyard(P1, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let z = s
        .find_on_battlefield(P0, &ZARETH_SAN_THE_TRICKSTER)
        .unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let shock = s.find_in_graveyard(P1, &SHOCK).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[z], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    // An instant card in the graveyard is no permanent card.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(shock)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(count(&s, P0, "Grizzly Bears"), 1);
}

/// Zagras, Thief of Heartbeats: costs less per party member; others have deathtouch.
#[test]
fn zagras_costs_less_and_grants_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER, GRIZZLY_BEARS])
        .hand(P0, &[ZAGRAS_THIEF_OF_HEARTBEATS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ZAGRAS_THIEF_OF_HEARTBEATS,
        vec![],
        Payment::from_pool(),
    ));
    let z = s
        .find_on_battlefield(P0, &ZAGRAS_THIEF_OF_HEARTBEATS)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(z, Keyword::Haste));
}

/// Zagras: a creature of yours dealing combat damage to a planeswalker destroys it.
#[test]
fn zagras_destroys_a_planeswalker_damaged_in_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ZAGRAS_THIEF_OF_HEARTBEATS, GRIZZLY_BEARS])
        .battlefield(P1, &[NISSA_OF_SHADOWED_BOUGHS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let nissa = s
        .find_on_battlefield(P1, &NISSA_OF_SHADOWED_BOUGHS)
        .unwrap();
    let s = apply(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bears,
                target: AttackTarget::Planeswalker(nissa),
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &NISSA_OF_SHADOWED_BOUGHS)
            .is_none()
    );
}

/// Tazri, Beacon of Unity: costs less per party member; finds up to two party-type or Ally cards.
#[test]
fn tazri_looks_for_up_to_two_party_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[TAZRI_BEACON_OF_UNITY])
        .library(
            P0,
            &[
                PAIRED_TACTICIAN,
                KARGAN_WARLEADER,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let t = s.find_on_battlefield(P0, &TAZRI_BEACON_OF_UNITY).unwrap();
    let i = ability_index(&s, t, "Look at the top six");
    let s = resolve_top(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    let a = find_in_library(&s, P0, &PAIRED_TACTICIAN).unwrap();
    let b = find_in_library(&s, P0, &KARGAN_WARLEADER).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![a, bears]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![a, b]);
    assert!(s.find_in_hand(P0, &PAIRED_TACTICIAN).is_some());
    assert!(s.find_in_hand(P0, &KARGAN_WARLEADER).is_some());
}

#[test]
fn tazri_costs_less_per_party_member() {
    let s = Scenario::new()
        .battlefield(P0, &[KARGAN_WARLEADER])
        .hand(P0, &[TAZRI_BEACON_OF_UNITY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &TAZRI_BEACON_OF_UNITY, vec![], Payment::from_pool()).is_ok());
    let s = Scenario::new()
        .hand(P0, &[TAZRI_BEACON_OF_UNITY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    assert!(try_cast(&s, P0, &TAZRI_BEACON_OF_UNITY, vec![], Payment::from_pool()).is_err());
}

// ----- Party cards -----------------------------------------------------------------------------

fn member(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(OracleId::new(name), name, "{1}", subtypes, 1, 1)
}

fn full_party(b: Scenario) -> Scenario {
    b.permanent(P0, member("Test Cleric", &["Cleric"]))
        .permanent(P0, member("Test Rogue", &["Rogue"]))
        .permanent(P0, member("Test Warrior", &["Warrior"]))
}

/// Linvala, Shield of Sea Gate: with a full party, an opposing nonland permanent can't attack or
/// block and has its activated abilities shut off until your next turn.
#[test]
fn linvala_locks_down_a_permanent_with_a_full_party() {
    let s = full_party(Scenario::new())
        .battlefield(P0, &[LINVALA_SHIELD_OF_SEA_GATE])
        .battlefield(P1, &[RELIC_GOLEM, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .library(P0, &[FOREST, FOREST])
        .build();
    let golem = s.find_on_battlefield(P1, &RELIC_GOLEM).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })) || !s.stack.is_empty());
    // A land is no legal target.
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(forest)]
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = choose_targets(&s, P0, vec![Target::Object(golem)]);
    let s = resolve_top(&s);
    // On P1's own turn (before P0's next), the Golem's ability can't be activated.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain && s.priority.is_some()
    });
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let i = ability_index(&s, golem, "mills two");
    let mill = |s: &GameState| {
        activate(
            s,
            P1,
            golem,
            i,
            vec![Target::Player(P0)],
            Payment::tap(&forests),
        )
    };
    assert!(mill(&s).is_err(), "locked down");
    // Control: the same position without Linvala's trigger allows it.
    let control = Scenario::new()
        .active_player(P1)
        .battlefield(P1, &[RELIC_GOLEM, FOREST, FOREST])
        .build();
    let g = control.find_on_battlefield(P1, &RELIC_GOLEM).unwrap();
    let f = control.find_all_on_battlefield(P1, &FOREST);
    assert!(
        activate(
            &control,
            P1,
            g,
            i,
            vec![Target::Player(P0)],
            Payment::tap(&f)
        )
        .is_ok()
    );
}

/// Linvala: without a full party the trigger doesn't happen.
#[test]
fn linvala_does_nothing_without_a_full_party() {
    let s = Scenario::new()
        .battlefield(P0, &[LINVALA_SHIELD_OF_SEA_GATE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    // Linvala is a Wizard alone.
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

/// Linvala: sacrifice her to choose hexproof or indestructible for your creatures.
#[test]
fn linvala_sacrifice_grants_the_chosen_ability() {
    for (pick, hexproof) in [(0, true), (1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[LINVALA_SHIELD_OF_SEA_GATE, GRIZZLY_BEARS])
            .build();
        let l = s
            .find_on_battlefield(P0, &LINVALA_SHIELD_OF_SEA_GATE)
            .unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(l, Keyword::Flying));
        let i = ability_index(&s, l, "Sacrifice Linvala");
        let s = resolve_top(&activate(&s, P0, l, i, vec![], Payment::default()).unwrap());
        let s = option(&s, P0, pick);
        assert!(
            s.find_in_graveyard(P0, &LINVALA_SHIELD_OF_SEA_GATE)
                .is_some()
        );
        assert_eq!(s.has_keyword(bears, Keyword::Hexproof), hexproof);
        assert_eq!(s.has_keyword(bears, Keyword::Indestructible), !hexproof);
    }
}

/// Spoils of Adventure: costs {1} less per party member; gain 3 life and draw three cards.
#[test]
fn spoils_of_adventure_discounts_and_pays_out() {
    let build = |members: bool| {
        let mut b = Scenario::new()
            .hand(P0, &[SPOILS_OF_ADVENTURE])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, 2);
        if members {
            b = b
                .permanent(P0, member("Test Cleric", &["Cleric"]))
                .permanent(P0, member("Test Rogue", &["Rogue"]));
        }
        b.build()
    };
    assert!(
        try_cast(
            &build(false),
            P0,
            &SPOILS_OF_ADVENTURE,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &build(true),
        P0,
        &SPOILS_OF_ADVENTURE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Kaza, Roil Chaser: with two Wizards (Kaza and one more) as the ability
/// resolves, the next instant costs {2} less (fixed then, rule 608.2h);
/// only the next one.
#[test]
fn kaza_roil_chaser_fixes_the_reduction_as_it_resolves() {
    let blast = || {
        CardDefinition::instant(OracleId::new("test-blast"), "Test Blast", "{3}{R}")
            .spell(vec![TargetSpec::player()], Effect::damage(3, 0))
    };
    let s = Scenario::new()
        .battlefield(P0, &[KAZA_ROIL_CHASER])
        .permanent(
            P0,
            CardDefinition::creature(
                OracleId::new("test-wizard"),
                "Test Wizard",
                "{0}",
                &["Human", "Wizard"],
                1,
                1,
            ),
        )
        .card_in_hand(P0, blast())
        .card_in_hand(P0, blast())
        .build();
    let kaza = s.find_on_battlefield(P0, &KAZA_ROIL_CHASER).unwrap();
    assert!(s.has_keyword(kaza, Keyword::Flying));
    assert!(s.has_keyword(kaza, Keyword::Haste));
    let s = resolve_top(&activate(&s, P0, kaza, 2, vec![], Payment::from_pool()).unwrap());
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    let blasts = s.player(P0).hand.clone();
    let blast_at = |s: &GameState, card: ObjectId| {
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    let s = resolve_top(&blast_at(&s, blasts[0]).unwrap());
    assert_eq!(s.player(P1).life, 17);
    let s = Scenario::new().mana(P0, ManaType::Red, 2).add_to(&s);
    assert!(blast_at(&s, blasts[1]).is_err(), "only the next spell");
}

// ----- Exact wording and rulings ---------------------------------------------------------

/// Akiri: an Equipment an opponent controls, on your creature, can be
/// chosen and unattached too.
#[test]
fn akiri_unattaches_an_opponents_equipment_from_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AKIRI_FEARLESS_VOYAGER, GRIZZLY_BEARS])
        .attached(P0, &UTILITY_KNIFE, P0, &GRIZZLY_BEARS)
        .attached(P1, &UTILITY_KNIFE, P0, &GRIZZLY_BEARS)
        .mana(P0, ManaType::White, 1)
        .build();
    let akiri = s.find_on_battlefield(P0, &AKIRI_FEARLESS_VOYAGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_on_battlefield(P0, &UTILITY_KNIFE).unwrap();
    let theirs = s.find_on_battlefield(P1, &UTILITY_KNIFE).unwrap();
    let i = ability_index(&s, akiri, "unattach");
    let s = resolve_top(&activate(&s, P0, akiri, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    assert!(s.pending.is_some(), "two Equipment to choose from");
    let s = choose(&s, P0, vec![theirs]);
    assert_eq!(s.object(theirs).unwrap().attached_to, None);
    assert_eq!(s.object(mine).unwrap().attached_to, Some(bears));
    assert!(s.object(bears).unwrap().tapped);
}

/// Moss-Pit Skeleton: counters put on two creatures at once trigger it once
/// for each creature.
#[test]
fn moss_pit_skeleton_triggers_for_each_creature_that_gets_counters() {
    let grow = CardDefinition::sorcery(OracleId::new("test-grow"), "Test Grow", "{0}").spell(
        vec![],
        Effect::PutCounters {
            on: Objects::Matching(ObjectFilter::creature().you_control()),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .graveyard(P0, &[MOSS_PIT_SKELETON])
        .card_in_hand(P0, grow)
        .library(P0, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-grow"),
        vec![],
        Payment::default(),
    ));
    assert_eq!(s.stack.len(), 2, "one trigger per creature");
}

/// Omnath, third landfall: 4 damage to each opponent and each planeswalker
/// you don't control (not your own).
#[test]
fn omnath_third_landfall_hits_only_opposing_planeswalkers() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                OMNATH_LOCUS_OF_CREATION,
                MURASA_ROOTGRAZER,
                MURASA_ROOTGRAZER,
            ],
        )
        .permanent(P0, test_jace())
        .permanent(P1, test_jace())
        .hand(P0, &[FOREST, FOREST, FOREST])
        .build();
    let grazers = s.find_all_on_battlefield(P0, &MURASA_ROOTGRAZER);
    let put = |s: &GameState, g: ObjectId| {
        let i = ability_index(s, g, "from your hand");
        let s = resolve_top(&activate(s, P0, g, i, vec![], Payment::default()).unwrap());
        let forest = s.find_in_hand(P0, &FOREST).unwrap();
        let s = choose(&s, P0, vec![forest]);
        resolve_top(&s)
    };
    let s = play_land(&s, P0, &FOREST);
    let s = resolve_top(&s);
    let s = put(&s, grazers[0]);
    let s = put(&s, grazers[1]);
    let jace = OracleId::new("test-jace");
    assert!(s.find_on_battlefield(P0, &jace).is_some(), "mine is spared");
    assert!(s.find_on_battlefield(P1, &jace).is_none(), "theirs takes 4");
    assert_eq!(s.player(P1).life, 16);
}

/// A spell whose additional cost is life or a sacrifice can't be cast.
#[test]
fn yasharn_stops_both_ways_to_pay_for_final_payment() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FINAL_PAYMENT])
        .battlefield(P0, &[YASHARN_IMPLACABLE_EARTH, GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let with = |additional: Vec<AdditionalCost>| {
        let payment = Payment {
            additional,
            ..Payment::from_pool()
        };
        try_cast(&s, P0, &FINAL_PAYMENT, vec![Target::Object(bears)], payment)
    };
    assert!(with(vec![AdditionalCost::OneOf(0)]).is_err());
    let sacrifice = AdditionalCost::Sacrifice(bears);
    assert!(with(vec![AdditionalCost::OneOf(1), sacrifice.clone()]).is_err());
    assert!(with(vec![sacrifice]).is_err());
    assert!(with(vec![]).is_err());
    // Yasharn itself neither: it says so as the costs begin to be paid.
    let itself = AdditionalCost::Sacrifice(bf(&s, P0, &YASHARN_IMPLACABLE_EARTH));
    assert!(with(vec![AdditionalCost::OneOf(1), itself]).is_err());
    let card = s.find_in_hand(P0, &FINAL_PAYMENT).unwrap();
    assert!(!queries::can_cast(&s, card, false, None));
}
