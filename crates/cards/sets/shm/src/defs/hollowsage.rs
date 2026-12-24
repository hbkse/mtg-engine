use crate::helpers::*;
use crate::ids::HOLLOWSAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hollowsage: Whenever this creature becomes untapped, you may have target player discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWSAGE,
        "Hollowsage",
        "{3}{B}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(discard_for(1, PlayerRef::Target(0))),
            },
        )
        .with_text(
            "Whenever this creature becomes untapped, you may have target player discard a card.",
        ),
    )
}
