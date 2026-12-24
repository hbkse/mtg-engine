use crate::ids::CHANNELED_DRAGONFIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Channeled Dragonfire: Channeled Dragonfire deals 2 damage to any target.
// Harmonize {5}{R}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANNELED_DRAGONFIRE, "Channeled Dragonfire", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(Ability::harmonize("{5}{R}{R}"))
}
