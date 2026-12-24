use crate::ids::FEAR_OF_LOST_TEETH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fear of Lost Teeth: When this creature dies, it deals 1 damage to any target and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_LOST_TEETH,
        "Fear of Lost Teeth",
        "{B}",
        &["Nightmare"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        )
        .with_text("When this creature dies, it deals 1 damage to any target and you gain 1 life."),
    )
}
