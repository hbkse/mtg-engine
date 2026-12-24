use crate::ids::STARFIELD_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Starfield Shepherd: Flying
// When this creature enters, search your library for a basic Plains card or a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle.
// Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFIELD_SHEPHERD,
        "Starfield Shepherd",
        "{3}{W}{W}",
        &["Angel"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library().any_of(vec![ ObjectFilter::card_in_library() .supertype(Supertype::Basic) .subtype("Plains"), ObjectFilter::card_in_library() .with_type(CardType::Creature) .max_mana_value(1), ]), 1, CardDestination::Hand))
        .with_text("When this creature enters, search your library for a basic Plains card or a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::warp("{1}{W}"))
}
