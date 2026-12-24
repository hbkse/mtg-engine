use crate::ids::FODDER_TOSSER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fodder Tosser: {T}, Discard a card: This artifact deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FODDER_TOSSER, "Fodder Tosser", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text(
            "{T}, Discard a card: This artifact deals 2 damage to target player or planeswalker.",
        ),
    )
}
