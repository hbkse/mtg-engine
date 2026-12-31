use crate::helpers::*;
use crate::ids::AUROCHS_HERD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aurochs Herd: Trample
// When this creature enters, you may search your library for an Aurochs card, reveal it, put it into your hand, then shuffle.
// Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUROCHS_HERD, "Aurochs Herd", "{5}{G}", &["Aurochs"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Aurochs"),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for an Aurochs card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            // Rule 608.2h: the number is counted as the ability resolves.
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: count(
                    ObjectFilter::permanent()
                        .subtype("Aurochs")
                        .attacking()
                        .other(),
                ),
                toughness: Amount::Fixed(0),
            })
            .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs."),
        )
}
