use crate::ids::BITUMINOUS_BLAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bituminous Blast: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Bituminous Blast deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BITUMINOUS_BLAST, "Bituminous Blast", "{3}{B}{R}")
        .with_ability(Ability::cascade())
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
