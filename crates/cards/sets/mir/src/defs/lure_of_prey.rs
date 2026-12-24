use crate::ids::LURE_OF_PREY;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Lure of Prey: Cast this spell only if an opponent cast a creature spell this turn.
// You may put a green creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LURE_OF_PREY, "Lure of Prey", "{2}{G}{G}")
        .with_ability(Ability::CastOnly(Condition::happened_this_turn(
            EventFilter::cast(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
        )))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .color(Color::Green),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
}
