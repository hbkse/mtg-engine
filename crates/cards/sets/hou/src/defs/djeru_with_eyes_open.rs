use crate::helpers::*;
use crate::ids::DJERU_WITH_EYES_OPEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Djeru, With Eyes Open: Vigilance
// When Djeru enters, you may search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
// If a source would deal damage to a planeswalker you control, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DJERU_WITH_EYES_OPEN, "Djeru, With Eyes Open", "{3}{W}{W}", &["Human", "Warrior"], 4, 3).legendary().with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When Djeru enters, you may search your library for a planeswalker card, reveal it, put it into your hand, then shuffle."),
    )
    // Rule 615.1a.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(planeswalker().you_control()),
        to_player: None,
        from: Some(ObjectFilter::in_zone(FilterZone::Any)),
        amount: PreventionAmount::N(Amount::Fixed(1)),
        then: None,
    }))
}
