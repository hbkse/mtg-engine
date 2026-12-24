use crate::ids::NATURES_RHYTHM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nature's Rhythm: Search your library for a creature card with mana value X or less, put it onto the battlefield, then shuffle.
// Harmonize {X}{G}{G}{G}{G} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by an amount of generic mana equal to its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_RHYTHM, "Nature's Rhythm", "{X}{G}{G}")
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
        .with_ability(Ability::harmonize("{X}{G}{G}{G}{G}"))
}
