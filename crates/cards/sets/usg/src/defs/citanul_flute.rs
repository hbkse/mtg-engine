use crate::helpers::*;
use crate::ids::CITANUL_FLUTE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Citanul Flute: {X}, {T}: Search your library for a creature card with mana value X or less, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CITANUL_FLUTE, "Citanul Flute", "{5}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .with(Predicate::ManaValueAmount {
                        min: None,
                        max: Some(Box::new(Amount::X)),
                    }),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{X}, {T}: Search your library for a creature card with mana value X or less, reveal it, put it into your hand, then shuffle."),
    )
}
