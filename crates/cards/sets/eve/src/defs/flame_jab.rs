use crate::ids::FLAME_JAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flame Jab: Flame Jab deals 1 damage to any target.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_JAB, "Flame Jab", "{R}")
        .with_ability(Ability::retrace())
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
}
