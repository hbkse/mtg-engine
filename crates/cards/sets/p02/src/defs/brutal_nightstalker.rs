use crate::helpers::*;
use crate::ids::BRUTAL_NIGHTSTALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Brutal Nightstalker: When this creature enters, you may have target opponent discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUTAL_NIGHTSTALKER,
        "Brutal Nightstalker",
        "{3}{B}{B}",
        &["Nightstalker"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(discard_for(1, PlayerRef::Target(0))),
            },
        )
        .with_text("When this creature enters, you may have target opponent discard a card."),
    )
}
