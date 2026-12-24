use crate::ids::MORBID_HUNGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Morbid Hunger: Morbid Hunger deals 3 damage to any target. You gain 3 life.
// Flashback {7}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORBID_HUNGER, "Morbid Hunger", "{4}{B}{B}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
        )
        .with_ability(Ability::flashback("{7}{B}{B}"))
}
