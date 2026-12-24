use crate::ids::TORRENT_OF_STONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Torrent of Stone: Torrent of Stone deals 4 damage to target creature.
// Splice onto Arcane—Sacrifice two Mountains.
pub fn card() -> CardDefinition {
    let mountain = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain"));
    CardDefinition::instant(TORRENT_OF_STONE, "Torrent of Stone", "{3}{R}")
        .with_subtypes(&["Arcane"])
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
        .with_ability(Ability::splice_onto_arcane_with(vec![
            mountain(),
            mountain(),
        ]))
}
