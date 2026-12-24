use crate::ids::CEPHALID_ARISTOCRAT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cephalid Aristocrat: Whenever this creature becomes the target of a spell or ability, mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_ARISTOCRAT,
        "Cephalid Aristocrat",
        "{4}{U}",
        &["Octopus", "Noble"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever this creature becomes the target of a spell or ability, mill two cards.",
        ),
    )
}
