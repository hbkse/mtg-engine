use crate::ids::GLORYHEATH_LYNX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gloryheath Lynx: Lifelink
// Whenever this creature attacks while saddled, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORYHEATH_LYNX,
        "Gloryheath Lynx",
        "{1}{W}",
        &["Cat", "Mount"],
        2,
        3,
    )
    .with_ability(Ability::Keyword(Keyword::Lifelink))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(Land)
                    .supertype(Basic)
                    .subtype("Plains"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("Whenever this creature attacks while saddled, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::saddle(2))
}
