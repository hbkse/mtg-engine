use crate::ids::ARCHWAY_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Archway Angel: Flying. When this creature enters, you gain 2 life for each Gate you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHWAY_ANGEL, "Archway Angel", "{5}{W}", &["Angel"], 3, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().subtype("Gate").you_control(),
                        ),
                        what: Aggregate::Count,
                    }),
                    2,
                ),
            })
            .with_text("When this creature enters, you gain 2 life for each Gate you control."),
        )
}
