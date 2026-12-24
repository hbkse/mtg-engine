use crate::helpers::*;
use crate::ids::JOVEN_AND_CHANDLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Joven and Chandler: Whenever an artifact is put into a graveyard from the battlefield, put a number of +1/+1 counters equal to that artifact's mana value on Joven and Chandler.
// {R}{R}{R}, {T}: Gain control of target artifact until end of turn. Untap it. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOVEN_AND_CHANDLER,
        "Joven and Chandler",
        "{2}{R}{R}{R}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(artifact(), FilterZone::Battlefield),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever an artifact is put into a graveyard from the battlefield, put a number of +1/+1 counters equal to that artifact's mana value on Joven and Chandler."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}{R}"), Cost::Tap],
            vec![TargetSpec::object(artifact())],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("{R}{R}{R}, {T}: Gain control of target artifact until end of turn. Untap it. It gains haste until end of turn."),
    )
}
