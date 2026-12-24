use crate::ids::KARN_GILDED_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Karn, Gilded Guardian: Vigilance, trample When Karn enters, draw a card for each color among other artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARN_GILDED_GUARDIAN,
        "Karn, Gilded Guardian",
        "{2/W}{2/U}{2/B}{2/R}{2/G}",
        &["Golem"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Vigilance, Trample])
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                what: Aggregate::DistinctColors,
            },
        })
        .with_text(
            "When Karn enters, draw a card for each color among other artifacts you control.",
        ),
    )
}
