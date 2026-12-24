use crate::ids::SEED_OF_HOPE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Seed of Hope: Mill two cards. You may put a permanent card from among the milled cards into your hand. You gain 2 life. (To mill two cards, put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEED_OF_HOPE, "Seed of Hope", "{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            }
            .named("milled"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&CardType::PERMANENT_TYPES),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::gain_life(2),
        ]),
    )
}
