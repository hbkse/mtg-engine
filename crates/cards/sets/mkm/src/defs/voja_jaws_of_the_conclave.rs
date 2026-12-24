use crate::helpers::*;
use crate::ids::VOJA_JAWS_OF_THE_CONCLAVE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Voja, Jaws of the Conclave: Vigilance, trample, ward {3}
// Whenever Voja attacks, put X +1/+1 counters on each creature you control, where X is the number of Elves you control. Draw a card for each Wolf you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOJA_JAWS_OF_THE_CONCLAVE,
        "Voja, Jaws of the Conclave",
        "{2}{R}{G}{W}",
        &["Wolf"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Vigilance, Trample])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(ObjectFilter::permanent().subtype("Elf").you_control()),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::permanent().subtype("Wolf").you_control()),
                },
            ]),
        )
        .with_text("Whenever Voja attacks, put X +1/+1 counters on each creature you control, where X is the number of Elves you control. Draw a card for each Wolf you control."),
    )
}
