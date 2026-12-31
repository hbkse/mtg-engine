use crate::helpers::*;
use crate::ids::PUMMELER_FOR_HIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pummeler for Hire: Reach, vigilance
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, you gain X life, where X is the greatest power among Giants you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUMMELER_FOR_HIRE,
        "Pummeler for Hire",
        "{4}{G}",
        &["Giant", "Mercenary"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Giant")),
                what: Aggregate::GreatestPower,
            },
        })
        .with_text("When this creature enters, you gain X life, where X is the greatest power among Giants you control."),
    )
}
