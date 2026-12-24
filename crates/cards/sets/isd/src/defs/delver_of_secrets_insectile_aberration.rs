use crate::ids::DELVER_OF_SECRETS_INSECTILE_ABERRATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Delver of Secrets: At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If an instant or sorcery card is revealed this way, transform this creature.
// // Insectile Aberration: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DELVER_OF_SECRETS_INSECTILE_ABERRATION,
        "Delver of Secrets",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    // Whatever card it is: only then does its type matter.
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // Rule 701.20a.
                Effect::Reveal(Objects::named("taken")).named("revealed"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::card_in_library()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If an instant or sorcery card is revealed this way, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            DELVER_OF_SECRETS_INSECTILE_ABERRATION,
            "Insectile Aberration",
            "",
            &["Human", "Insect"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying]),
    )
}
