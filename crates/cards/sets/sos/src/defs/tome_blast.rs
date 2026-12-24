use crate::ids::TOME_BLAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tome Blast: Tome Blast deals 2 damage to any target.
// Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOME_BLAST, "Tome Blast", "{1}{R}")
        .with_ability(Ability::flashback("{4}{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
