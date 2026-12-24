use crate::helpers::*;
use crate::ids::SERVANT_OF_VOLRATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Servant of Volrath: When this creature leaves the battlefield, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERVANT_OF_VOLRATH,
        "Servant of Volrath",
        "{2}{B}",
        &["Minion"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature leaves the battlefield, sacrifice a creature."),
    )
}
