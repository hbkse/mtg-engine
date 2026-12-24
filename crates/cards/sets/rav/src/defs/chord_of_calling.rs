use crate::ids::CHORD_OF_CALLING;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Chord of Calling: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHORD_OF_CALLING, "Chord of Calling", "{X}{G}{G}{G}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::X),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            },
        )
}
