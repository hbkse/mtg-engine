use crate::ids::TRANSIT_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Transit Mage: When this creature enters, you may search your library for an artifact card with mana value 4 or 5, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSIT_MAGE,
        "Transit Mage",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
                    .min_mana_value(4)
                    .max_mana_value(5),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            }),
        })
        .with_text("When this creature enters, you may search your library for an artifact card with mana value 4 or 5, reveal it, put it into your hand, then shuffle."),
    )
}
