use crate::helpers::*;
use crate::ids::PATTERN_MATCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Pattern Matcher: When this creature enters, you may search your library for a card with the same name as another creature you control, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATTERN_MATCHER, "Pattern Matcher", "{4}", &["Golem"], 3, 3)
        .also_type(Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                // Rule 201.2: the same name as another creature you control.
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .shares(SharedQuality::Name, creatures_you_control().other()),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            })
            .with_text("When this creature enters, you may search your library for a card with the same name as another creature you control, reveal it, put it into your hand, then shuffle."),
        )
}
