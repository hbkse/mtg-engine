use crate::ids::SALVAGE_SCUTTLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Salvage Scuttler: Whenever this creature attacks, return an artifact you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVAGE_SCUTTLER,
        "Salvage Scuttler",
        "{4}{U}",
        &["Crab"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                    1,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "Whenever this creature attacks, return an artifact you control to its owner's hand.",
        ),
    )
}
