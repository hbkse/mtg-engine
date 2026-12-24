use crate::helpers::*;
use crate::ids::BOSSS_CHAUFFEUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Boss's Chauffeur: This creature enters with a number of +1/+1 counters on it equal to one plus the number of other creatures you control.
// Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
// When this creature dies, create a 1/1 green and white Citizen creature token for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOSSS_CHAUFFEUR,
        "Boss's Chauffeur",
        "{4}{W}",
        &["Elf", "Citizen"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Plus(Box::new(count(creatures_you_control().other())), 1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: the counters it had as it died.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ncc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            ),
        )
        .with_text("When this creature dies, create a 1/1 green and white Citizen creature token for each +1/+1 counter on it."),
    )
}
