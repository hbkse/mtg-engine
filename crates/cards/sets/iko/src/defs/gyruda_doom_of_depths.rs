use crate::ids::GYRUDA_DOOM_OF_DEPTHS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gyruda, Doom of Depths: Companion — Your starting deck contains only cards with even mana values. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// When Gyruda enters, each player mills four cards. Put a creature card with an even mana value from among the milled cards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GYRUDA_DOOM_OF_DEPTHS,
        "Gyruda, Doom of Depths",
        "{4}{U/B}{U/B}",
        &["Demon", "Kraken"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: ObjectFilter::in_zone(FilterZone::Any),
        must: ObjectFilter::in_zone(FilterZone::Any).even_mana_value(),
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(4),
            }.named("milled"),
            // Rule 110.2a: under your control, whoever owns it.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .even_mana_value(),
                min: 1,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When Gyruda enters, each player mills four cards. Put a creature card with an even mana value from among the milled cards onto the battlefield under your control."),
    )
}
