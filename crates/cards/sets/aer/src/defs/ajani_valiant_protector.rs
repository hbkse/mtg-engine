use crate::helpers::*;
use crate::ids::AJANI_VALIANT_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani, Valiant Protector: +2: Put two +1/+1 counters on up to one target creature.
// +1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order.
// −11: Put X +1/+1 counters on target creature, where X is your life total. That creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_VALIANT_PROTECTOR,
        "Ajani, Valiant Protector",
        "{4}{G}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("+2: Put two +1/+1 counters on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("+1: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -11,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::LifeOf(PlayerRef::Controller),
                },
                Effect::gain_keyword(Objects::Target(0), Trample),
            ]),
        )
        .with_text("−11: Put X +1/+1 counters on target creature, where X is your life total. That creature gains trample until end of turn."),
    )
}
