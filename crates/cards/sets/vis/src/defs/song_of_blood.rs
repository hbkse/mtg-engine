use crate::helpers::*;
use crate::ids::SONG_OF_BLOOD;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Song of Blood: Mill four cards. Whenever a creature attacks this turn, it gets +1/+0 until end of turn for each creature card put into your graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SONG_OF_BLOOD, "Song of Blood", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }
            .named("milled"),
            Effect::SetX(count(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_own()
                    .among(Objects::named("milled")),
            )),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(ObjectFilter::creature()))),
                Effect::Pump {
                    what: Objects::Triggering,
                    power: Amount::X,
                    toughness: Amount::Fixed(0),
                },
            )
            .this_turn(),
        ]),
    )
}
