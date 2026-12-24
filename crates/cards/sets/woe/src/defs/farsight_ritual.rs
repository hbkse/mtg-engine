use crate::ids::FARSIGHT_RITUAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Farsight Ritual: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Look at the top four cards of your library. If this spell was bargained, look at the top eight cards of your library instead. Put two of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FARSIGHT_RITUAL, "Farsight Ritual", "{2}{U}{U}")
        .with_ability(Ability::bargain())
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::IfElse {
                    condition: Box::new(Condition::bargained()),
                    then: Box::new(Amount::Fixed(8)),
                    otherwise: Box::new(Amount::Fixed(4)),
                }),
                filter: ObjectFilter::card_in_library(),
                min: 2,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
}
