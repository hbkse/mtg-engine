use crate::ids::GRAPESHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Grapeshot: Grapeshot deals 1 damage to any target.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAPESHOT, "Grapeshot", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::storm())
}
