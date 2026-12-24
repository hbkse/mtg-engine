use crate::ids::INSPIRATION_FROM_BEYOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Inspiration from Beyond: Mill three cards, then return an instant or sorcery card from your graveyard to your hand. Flashback {5}{U}{U}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSPIRATION_FROM_BEYOND, "Inspiration from Beyond", "{2}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().any_type(&[Instant, Sorcery]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_ability(Ability::flashback("{5}{U}{U}"))
}
