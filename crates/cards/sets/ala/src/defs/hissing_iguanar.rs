use crate::ids::HISSING_IGUANAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hissing Iguanar: Whenever another creature dies, you may have this creature deal 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HISSING_IGUANAR,
        "Hissing Iguanar",
        "{2}{R}",
        &["Lizard"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![TargetSpec::player_or_planeswalker()],
            // "You may ... target X" is a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::damage(1, 0)),
            },
        )
        .with_text("Whenever another creature dies, you may have this creature deal 1 damage to target player or planeswalker."),
    )
}
