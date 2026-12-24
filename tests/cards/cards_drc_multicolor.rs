//! Aetherdrift Commander (DRC) multicolored cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn drcm_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn drcm_blue(n: u32) -> Scenario {
    Scenario::new()
        .battlefield(P0, &[HASHATON_SCARABS_FIST])
        .mana(P0, ManaType::Blue, n)
}

/// Hashaton, Scarab's Fist: pay {2}{U} for a discarded creature card and get
/// a tapped 4/4 black Zombie copy of it.
#[test]
fn hashaton_scarabs_fist_copies_a_discarded_creature() {
    let s = drcm_blue(5)
        .hand(P0, &[MERFOLK_LOOTER, SERRA_ANGEL])
        .battlefield(P0, &[MERFOLK_LOOTER])
        .library(P0, &[SHOCK])
        .build();
    let looter = bf(&s, P0, &MERFOLK_LOOTER);
    let i = ability_index(&s, looter, "Draw");
    let s = resolve_top(&activate(&s, P0, looter, i, vec![], Payment::default()).unwrap());
    let angel = s.find_in_hand(P0, &SERRA_ANGEL).unwrap();
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    assert!(
        choose(&s, P0, vec![shock]).stack.is_empty(),
        "not a creature"
    );
    let s = choose(&s, P0, vec![angel]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let no = pay(&s, P0, None);
    assert!(drcm_named(&no, P0, "Serra Angel").is_empty());
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let copy = drcm_named(&s, P0, "Serra Angel")[0];
    let o = s.object(copy).unwrap();
    assert!(o.card.is_token && o.tapped);
    assert_eq!(pt(&s, copy), (4, 4));
    assert!(s.has_keyword(copy, Keyword::Flying));
    let c = s.characteristics(copy).unwrap();
    assert_eq!(c.colors, vec![Color::Black]);
    assert!(c.has_subtype("Zombie") && !c.has_subtype("Angel"));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some(), "it stays");
}

fn pia(energy: u32) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[PIA_NALAAR_CHIEF_MECHANIC, ORNITHOPTER, GRIZZLY_BEARS])
        .battlefield(P0, &[STEEL_OVERSEER])
        .attached(P0, &MARAUDERS_AXE, P0, &ORNITHOPTER)
        .unknown_library(P0, 5)
        .build();
    s.player_mut(P0).set_energy(energy);
    s
}

/// Pia Nalaar, Chief Mechanic: {E}{E} once for artifact creatures dealing
/// combat damage to a player together, not for another creature.
#[test]
fn pia_nalaar_chief_mechanic_gets_energy_once_a_combat() {
    let s = pia(0);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let hit = hit_unblocked(&s, bears);
    assert!(hit.stack.is_empty(), "not an artifact");
    let two = [bf(&s, P0, &ORNITHOPTER), bf(&s, P0, &STEEL_OVERSEER)];
    let s = attack(&to_declare_attackers(&s), P0, &two, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 1);
    assert_eq!(resolve_top(&s).player(P0).energy(), 2);
}

/// Pia Nalaar, Chief Mechanic: at your end step, pay X {E} for an X/X
/// Nalaar Aetherjet with flying and crew 2.
#[test]
fn pia_nalaar_chief_mechanic_builds_an_aetherjet() {
    let s = advance_until(&pia(4), |s| s.turn.step == Step::End);
    let s = resolve_top(&s);
    let none = option(&s, P0, 4);
    assert!(drcm_named(&none, P0, "Nalaar Aetherjet").is_empty());
    let s = option(&s, P0, 2);
    assert_eq!(s.player(P0).energy(), 1);
    let jet = drcm_named(&s, P0, "Nalaar Aetherjet")[0];
    let c = s.characteristics(jet).unwrap();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));
    assert!(!s.is_creature(jet), "a Vehicle");
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = s
        .abilities_of(jet)
        .iter()
        .position(|a| *a == Ability::crew(2))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, jet, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(pt(&s, jet), (3, 3));
    assert!(s.has_keyword(jet, Keyword::Flying));

    let broke = resolve_top(&advance_until(&pia(0), |s| s.turn.step == Step::End));
    assert!(drcm_named(&broke, P0, "Nalaar Aetherjet").is_empty());
}

/// Saheeli, Radiant Creator: {E} for each Artificer or artifact spell, once
/// for a spell that is both.
#[test]
fn saheeli_radiant_creator_counts_artificer_and_artifact_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_RADIANT_CREATOR])
        .hand(
            P0,
            &[
                ORNITHOPTER,
                WEAPONCRAFT_ENTHUSIAST,
                STEEL_OVERSEER,
                GRIZZLY_BEARS,
            ],
        )
        .mana(P0, ManaType::Black, 3)
        .mana(P0, ManaType::Green, 4)
        .build();
    let none = Payment::from_pool;
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], none());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_stack(&cast(&resolve_top(&s), P0, &ORNITHOPTER, vec![], none()));
    assert_eq!(s.player(P0).energy(), 1);
    let s = resolve_stack(&cast(&s, P0, &WEAPONCRAFT_ENTHUSIAST, vec![], none()));
    assert_eq!(s.player(P0).energy(), 2);
}

/// Saheeli, Radiant Creator: pay {E}{E}{E} for a hasty 5/5 artifact creature
/// copy of any permanent you control, sacrificed at the next end step.
#[test]
fn saheeli_radiant_creator_copies_a_permanent_for_a_turn() {
    let build = |energy| {
        let mut s = Scenario::new()
            .battlefield(P0, &[SAHEELI_RADIANT_CREATOR, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .build();
        s.player_mut(P0).set_energy(energy);
        resolve_top(&advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat
        }))
    };
    let two = build(2);
    assert_eq!(two.player(P0).energy(), 2);
    assert!(two.stack.is_empty());

    let s = build(3);
    let declined = option(&s, P0, 1);
    assert_eq!(declined.player(P0).energy(), 3);
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 0);
    let forest = bf(&s, P0, &FOREST);
    let theirs = bf(&s, P1, &GRIZZLY_BEARS);
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(theirs)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "not one you control");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    let copy = *drcm_named(&s, P0, "Forest")
        .iter()
        .find(|id| **id != forest)
        .unwrap();
    let c = s.characteristics(copy).unwrap();
    for t in [CardType::Artifact, CardType::Creature, CardType::Land] {
        assert!(c.types.contains(&t), "{t:?}");
    }
    assert!(c.has_subtype("Forest"));
    assert_eq!(pt(&s, copy), (5, 5));
    assert!(s.has_keyword(copy, Keyword::Haste));
    let s = through_end_step(&s);
    assert_eq!(drcm_named(&s, P0, "Forest"), vec![forest]);
}

/// Temmet, Naktamun's Will: attacking loots, and each card drawn pumps your
/// Zombies.
#[test]
fn temmet_naktamuns_will_pumps_zombies_for_each_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMMET_NAKTAMUNS_WILL, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[WALKING_CORPSE])
        .hand(P0, &[DIVINATION])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let temmet = bf(&s, P0, &TEMMET_NAKTAMUNS_WILL);
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &DIVINATION, vec![], Payment::from_pool()));
    assert_eq!(s.stack.len(), 2, "once for each card");
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, temmet), (6, 6));
    assert_eq!(pt(&s, corpse), (4, 4));
    assert_eq!(pt(&s, bears), (2, 2));
    assert_eq!(pt(&s, bf(&s, P1, &WALKING_CORPSE)), (2, 2));

    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    assert_eq!(s.stack.len(), 1, "whenever you attack, with anything");
    let s = resolve_top(&s);
    let forest = s.player(P0).hand[0];
    let s = resolve_stack(&choose(&s, P0, vec![forest]));
    assert_eq!(pt(&s, corpse), (5, 5));
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

/// Stridehangar Automaton's ruling: what the effect says of its tokens is
/// said of the additional Thopter too (Saheeli sacrifices both, Hashaton's
/// enter tapped), but not what they're created with.
#[test]
fn stridehangar_automatons_thopter_goes_with_the_other_tokens() {
    let mut s = Scenario::new()
        .battlefield(P0, &[SAHEELI_RADIANT_CREATOR, STRIDEHANGAR_AUTOMATON])
        .battlefield(P0, &[SOL_RING])
        .build();
    s.player_mut(P0).set_energy(3);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = option(&resolve_top(&s), P0, 0);
    let ring = bf(&s, P0, &SOL_RING);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let thopter = drcm_named(&s, P0, "Thopter Token")[0];
    assert!(!s.has_keyword(thopter, Keyword::Haste));
    let s = through_end_step(&s);
    assert!(drcm_named(&s, P0, "Thopter Token").is_empty());
    assert_eq!(drcm_named(&s, P0, "Sol Ring"), vec![ring]);

    let s = drcm_blue(3)
        .battlefield(P0, &[MERFOLK_LOOTER, STRIDEHANGAR_AUTOMATON])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[SHOCK])
        .build();
    let looter = bf(&s, P0, &MERFOLK_LOOTER);
    let i = ability_index(&s, looter, "Draw");
    let s = resolve_top(&activate(&s, P0, looter, i, vec![], Payment::default()).unwrap());
    let card = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
    let s = pay(
        &resolve_top(&choose(&s, P0, vec![card])),
        P0,
        Some(Payment::from_pool()),
    );
    let thopter = drcm_named(&s, P0, "Thopter Token")[0];
    assert!(s.object(thopter).unwrap().tapped);
}
