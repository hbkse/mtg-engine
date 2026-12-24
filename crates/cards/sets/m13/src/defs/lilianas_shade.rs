use crate::helpers::*;
use crate::ids::LILIANAS_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Liliana's Shade: When this creature enters, you may search your library for a Swamp card, reveal it, put it into your hand, then shuffle.
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_SHADE,
        "Liliana's Shade",
        "{2}{B}{B}",
        &["Shade"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Swamp"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            }),
        })
        .with_text("When this creature enters, you may search your library for a Swamp card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
