use crate::ids::VOLCANIC_SPITE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, DamageTo, Effect, LibraryPosition, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volcanic Spite: Volcanic Spite deals 3 damage to target creature, planeswalker, or battle. You may put a card from your hand on the bottom of your library. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLCANIC_SPITE, "Volcanic Spite", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Creature,
            CardType::Planeswalker,
            CardType::Battle,
        ]))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(3),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().you_own(),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::named("taken"),
                        position: LibraryPosition::Bottom,
                    },
                    Effect::draw(1),
                ]),
            ),
        ]),
    )
}
