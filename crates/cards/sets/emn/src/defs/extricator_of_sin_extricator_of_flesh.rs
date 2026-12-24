use crate::helpers::*;
use crate::ids::EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Extricator of Sin: When this creature enters, you may sacrifice another permanent. If you do, create a 3/2 colorless Eldrazi Horror creature token.
// Delirium — At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, transform this creature.
// // Extricator of Flesh: Eldrazi you control have vigilance.
// {2}, {T}, Sacrifice a non-Eldrazi creature: Create a 3/2 colorless Eldrazi Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH,
        "Extricator of Sin",
        "{2}{W}",
        &["Human", "Cleric"],
        0,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().other(),
            },
            then: Some(Box::new(Effect::create_tokens(
                token("emn", token_ids::ELDRAZI_HORROR),
                1,
            ))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another permanent. If you do, create a 3/2 colorless Eldrazi Horror creature token."),
    )
    .with_ability(
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::your_upkeep(),
            delirium(),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Delirium — At the beginning of your upkeep, if there are four or more card types among cards in your graveyard, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            EXTRICATOR_OF_SIN_EXTRICATOR_OF_FLESH,
            "Extricator of Flesh",
            "",
            &["Eldrazi", "Horror"],
            3,
            5,
        )
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Eldrazi").you_control(),
            Keyword::Vigilance,
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().not_subtype("Eldrazi")),
                ],
                vec![],
                Effect::create_tokens(token("emn", token_ids::ELDRAZI_HORROR), 1),
            )
            .with_text("{2}, {T}, Sacrifice a non-Eldrazi creature: Create a 3/2 colorless Eldrazi Horror creature token."),
        ),
    )
}
