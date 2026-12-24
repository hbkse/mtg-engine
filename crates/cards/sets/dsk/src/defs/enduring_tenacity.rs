use crate::helpers::*;
use crate::ids::ENDURING_TENACITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Enduring Tenacity: Whenever you gain life, target opponent loses that much life.
// When Enduring Tenacity dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_TENACITY,
        "Enduring Tenacity",
        "{2}{B}{B}",
        &["Snake", "Glimmer"],
        4,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you gain life, target opponent loses that much life."),
    )
    .with_ability(enduring_return(
        "When Enduring Tenacity dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment.",
    ))
}
