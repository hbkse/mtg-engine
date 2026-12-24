use crate::ids::HONOR_THE_FALLEN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Honor the Fallen: Exile all creature cards from all graveyards. You gain 1 life for each card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HONOR_THE_FALLEN, "Honor the Fallen", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            ))
            .named("exiled"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("exiled"),
            },
        ]),
    )
}
