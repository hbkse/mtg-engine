use crate::helpers::*;
use crate::ids::DOUBLING_CHANT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, Together};

// Doubling Chant: For each creature you control, you may search your library for a creature card with the same name as that creature. Put those cards onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let yours = creatures_you_control();
    CardDefinition::sorcery(DOUBLING_CHANT, "Doubling Chant", "{5}{G}").spell(
        vec![],
        // Rule 201.2: each card found shares its name with a different
        // creature you control.
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .shares(SharedQuality::Name, yours.clone()),
            max: Amount::Fixed(i32::MAX),
            together: vec![Together::EachSharesANameWithADifferent(Box::new(yours))],
            destination: CardDestination::Battlefield,
        },
    )
}
