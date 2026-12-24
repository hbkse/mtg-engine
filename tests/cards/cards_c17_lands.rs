//! Commander 2017 (C17) lands.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Path of Ancestry enters tapped; without a commander its ability adds no
/// mana (the ruling, rule 903.4f).
#[test]
fn path_of_ancestry() {
    let s = Scenario::new().hand(P0, &[PATH_OF_ANCESTRY]).build();
    let s = play_land(&s, P0, &PATH_OF_ANCESTRY);
    assert!(s.object(bf(&s, P0, &PATH_OF_ANCESTRY)).unwrap().tapped);
    let s = Scenario::new().battlefield(P0, &[PATH_OF_ANCESTRY]).build();
    let path = bf(&s, P0, &PATH_OF_ANCESTRY);
    let index = s
        .abilities_of(path)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = activate(&s, P0, path, index, vec![], Payment::default()).unwrap();
    assert!(s.object(path).unwrap().tapped);
    assert!(s.player(P0).mana_pool.units.is_empty());
}

/// "When that mana is spent to cast a creature spell that shares a creature
/// type with your commander, scry 1", with the mana made green and every
/// card you own taken for a commander, so a creature spell shares its own
/// types.
#[test]
fn path_of_ancestry_scries_for_a_shared_creature_type() {
    let mut path = with_commanders(&PATH_OF_ANCESTRY);
    path.oracle_id = Some(OracleId::new("test-path"));
    for a in path.abilities.iter_mut() {
        if let Ability::Activated(a) = a
            && let Effect::ProduceMana { mana, .. } = &mut a.effect
        {
            *mana = ManaProduce::Fixed(vec![ManaType::Green]);
        }
    }
    let typeless = CardDefinition::creature(OracleId::new("test-none"), "None", "{G}", &[], 1, 1);
    let sorcery = CardDefinition::sorcery(OracleId::new("test-sorcery"), "Sorcery", "{G}")
        .spell(vec![], Effect::gain_life(1));
    for (spell, with_path, scries) in [
        (
            mtg_engine::registry::card(&LLANOWAR_ELVES).unwrap(),
            true,
            true,
        ),
        (
            mtg_engine::registry::card(&LLANOWAR_ELVES).unwrap(),
            false,
            false,
        ),
        (typeless, true, false),
        (sorcery, true, false),
    ] {
        let id = spell.oracle_id.clone().unwrap();
        let s = Scenario::new()
            .permanent(P0, path.clone())
            .battlefield(P0, &[FOREST])
            .card_in_hand(P0, spell)
            .library(P0, &[FOREST])
            .build();
        let (land, ability) = if with_path {
            let path = bf(&s, P0, &OracleId::new("test-path"));
            (path, ability_index(&s, path, "{T}"))
        } else {
            (bf(&s, P0, &FOREST), 0)
        };
        let payment = Payment {
            mana_sources: vec![ManaSource::new(land, ability, None)],
            ..Payment::default()
        };
        let s = cast(&s, P0, &id, vec![], payment);
        assert_eq!(s.stack.len(), if scries { 2 } else { 1 });
        let s = resolve_top(&s);
        // The scry resolves first, with the spell still on the stack.
        assert_eq!(s.pending.is_some(), scries);
    }
}
