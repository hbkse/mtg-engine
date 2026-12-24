use crate::helpers::*;
use crate::ids::ABERRANT_RESEARCHER_PERFECTED_FORM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Aberrant Researcher: Flying
// At the beginning of your upkeep, mill a card. If an instant or sorcery card was milled this way, transform this creature. (To mill a card, put the top card of your library into your graveyard.)
// // Perfected Form: Flying
pub fn card() -> CardDefinition {
    let perfected = CardDefinition::creature(
        ABERRANT_RESEARCHER_PERFECTED_FORM,
        "Perfected Form",
        "",
        &["Insect", "Horror"],
        5,
        4,
    )
    .with_color_indicator(&[Color::Blue])
    .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        ABERRANT_RESEARCHER_PERFECTED_FORM,
        "Aberrant Researcher",
        "{3}{U}",
        &["Human", "Insect"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("milled"),
                // Rule 701.17a: the card milled, wherever it ended up (a
                // replacement effect may have sent it elsewhere).
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                            .among(Objects::named("milled"))
                            .with(Predicate::Type(vec![CardType::Instant, CardType::Sorcery]))),
                        n: 1,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, mill a card. If an instant or sorcery card was milled this way, transform this creature."),
    )
    .with_back_face(perfected)
}
