use crate::ids::CACHE_RAIDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cache Raiders: At the beginning of your upkeep, return a permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACHE_RAIDERS,
        "Cache Raiders",
        "{3}{U}{U}",
        &["Merfolk", "Rogue"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // Not targeted: chosen as it resolves.
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control(),
                    1,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "At the beginning of your upkeep, return a permanent you control to its owner's hand.",
        ),
    )
}
