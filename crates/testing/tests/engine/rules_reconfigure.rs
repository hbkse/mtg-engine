//! Reconfigure (rule 702.151) and the Equipment rules it changes (301.5c).

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn reconfigure(
    s: &GameState,
    equipment: ObjectId,
    creature: ObjectId,
    lands: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, equipment, "Reconfigure");
    activate(
        s,
        P0,
        equipment,
        index,
        vec![Target::Object(creature)],
        Payment::tap(lands),
    )
}

fn unattach(
    s: &GameState,
    equipment: ObjectId,
    lands: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let index = ability_index(s, equipment, "Unattach");
    activate(s, P0, equipment, index, vec![], Payment::tap(lands))
}

#[test]
fn reconfigure_attaches_and_the_equipment_stops_being_a_creature() {
    // Rules 702.151 / 702.151a-b: attached to another creature, it isn't a creature
    // (and loses its creature types, 205.1a), but stays an artifact
    // Equipment that equips.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, LIZARD_BLADES, BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.is_creature(blades));
    let s = resolve_top(&reconfigure(&s, blades, bear, &mountains).unwrap());
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    assert!(!s.is_creature(blades));
    let c = s.characteristics(blades).unwrap();
    assert!(c.types.contains(&CardType::Artifact));
    assert!(c.has_subtype("Equipment"));
    assert!(!c.has_subtype("Lizard"));
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn reconfigure_targets_another_creature_you_control() {
    // Rule 702.151a: "another target creature you control".
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, LIZARD_BLADES])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(reconfigure(&s, blades, theirs, &mountains).is_err());
    assert!(reconfigure(&s, blades, blades, &mountains).is_err());
}

#[test]
fn reconfigure_only_as_a_sorcery() {
    // Rule 702.151a: "Activate only as a sorcery" (602.5d).
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, LIZARD_BLADES, BEAR_CUB])
        .step(Step::BeginningOfCombat)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(reconfigure(&s, blades, bear, &mountains).is_err());
}

#[test]
fn unattach_only_while_attached_and_it_becomes_a_creature_again() {
    // Rules 702.151a-b: the unattach ability needs it attached to a
    // creature; unattached, it's a creature again.
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                LIZARD_BLADES,
                BEAR_CUB,
            ],
        )
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(unattach(&s, blades, &mountains[..2]).is_err());
    let s = resolve_top(&reconfigure(&s, blades, bear, &mountains[..2]).unwrap());
    let s = resolve_top(&unattach(&s, blades, &mountains[2..]).unwrap());
    assert_eq!(s.object(blades).unwrap().attached_to, None);
    assert!(s.is_creature(blades));
    assert!(s.characteristics(blades).unwrap().has_subtype("Lizard"));
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
}

#[test]
fn moving_to_another_creature_keeps_it_a_noncreature() {
    // Rule 702.151b: unattached from the first creature and attached to
    // the second at once, it's still not a creature.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB, SAVANNAH_LIONS])
        .attached(P0, &LIZARD_BLADES, P0, &BEAR_CUB)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert!(!s.is_creature(blades));
    let s = resolve_top(&reconfigure(&s, blades, lions, &mountains).unwrap());
    assert_eq!(s.object(blades).unwrap().attached_to, Some(lions));
    assert!(!s.is_creature(blades));
    assert!(s.has_keyword(lions, Keyword::DoubleStrike));
}

#[test]
fn equipped_creature_leaving_makes_it_a_creature_again() {
    // Rules 704.5n / 702.151b: the Equipment becomes unattached as the
    // creature dies, and is a creature again.
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &LIZARD_BLADES, P0, &BEAR_CUB)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P1)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::tap(&[mountain]),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert_eq!(s.object(blades).unwrap().attached_to, None);
    assert!(s.is_creature(blades));
}

#[test]
fn equipment_on_a_reconfigured_creature_falls_off() {
    // Rule 301.5c / 704.5n: once it stops being a creature, Equipment
    // attached to it becomes unattached.
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, BEAR_CUB, LIZARD_BLADES])
        .attached(P0, &FIRESHRIEKER, P0, &LIZARD_BLADES)
        .build();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let shrieker = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.object(shrieker).unwrap().attached_to, Some(blades));
    let s = resolve_top(&reconfigure(&s, blades, bear, &mountains).unwrap());
    assert_eq!(s.object(blades).unwrap().attached_to, Some(bear));
    assert_eq!(s.object(shrieker).unwrap().attached_to, None);
}

#[test]
fn still_a_creature_after_attaching_it_becomes_unattached() {
    // Rule 301.5c (Scryfall ruling): an Equipment with reconfigure that's
    // still a creature while attached (March of the Machines makes the
    // noncreature artifact a creature) becomes unattached; then it's a
    // creature on its own.
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEAR_CUB])
        .attached(P0, &LIZARD_BLADES, P0, &BEAR_CUB)
        .hand(P0, &[MARCH_OF_THE_MACHINES])
        .build();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let blades = s.find_on_battlefield(P0, &LIZARD_BLADES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MARCH_OF_THE_MACHINES,
        vec![],
        Payment::tap(&islands),
    ));
    assert_eq!(s.object(blades).unwrap().attached_to, None);
    assert!(s.is_creature(blades));
    assert_eq!(s.power(blades), Some(1));
}

/// Rules 702.151a / 107.14: "Reconfigure—Pay {2} or {E}{E}{E}": the cost is
/// one or the other, for attaching and for unattaching; it's reconfigure all
/// the same (attached, it isn't a creature).
#[test]
fn reconfigure_with_a_cost_that_isnt_mana() {
    let ripper = CardDefinition::creature(
        OracleId::new("test-ripper"),
        "Ripper",
        "{3}",
        &["Equipment", "Rhino"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_reconfigure_costs(vec![Cost::OneOf(vec![
        Cost::Mana(ManaCost::parse("{2}").unwrap()),
        Cost::PayEnergy(3),
    ])]);
    let mut s = Scenario::new()
        .permanent(P0, ripper)
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    s.players[0].set_energy(4);
    let ripper = s.find_on_battlefield_named(P0, "Ripper").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let list = queries::abilities(&s, ripper, None);
    assert_eq!(
        list[0].label, "Reconfigure—{2} or pay {E}{E}{E}",
        "{:?}",
        list[0].label
    );
    let one_of = |choice| Payment {
        additional: vec![AdditionalCost::OneOf(choice)],
        ..Payment::from_pool()
    };
    let on = vec![Target::Object(bear)];
    let s = resolve_top(&activate(&s, P0, ripper, 0, on, one_of(1)).unwrap());
    assert_eq!(s.object(ripper).unwrap().attached_to, Some(bear));
    assert!(!s.is_creature(ripper));
    assert_eq!(s.player(P0).energy(), 1);
    // One energy isn't enough again; the mana is.
    assert!(activate(&s, P0, ripper, 1, vec![], one_of(1)).is_err());
    let s = resolve_top(&activate(&s, P0, ripper, 1, vec![], one_of(0)).unwrap());
    assert_eq!(s.object(ripper).unwrap().attached_to, None);
    assert!(s.is_creature(ripper));
}
