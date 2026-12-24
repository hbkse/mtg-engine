use crate::ids::DIRECT_CURRENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Direct Current: Direct Current deals 2 damage to any target.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIRECT_CURRENT, "Direct Current", "{1}{R}{R}")
        .with_ability(Ability::jump_start())
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
