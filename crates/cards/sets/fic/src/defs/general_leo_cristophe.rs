use crate::helpers::*;
use crate::ids::GENERAL_LEO_CRISTOPHE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// General Leo Cristophe: When General Leo Cristophe enters, return up to one target creature card with mana value 3 or less from your graveyard to the battlefield. Then put a +1/+1 counter on General Leo Cristophe for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERAL_LEO_CRISTOPHE,
        "General Leo Cristophe",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(3)).optional()],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(creatures_you_control()),
                },
            ]),
        )
        .with_text("When General Leo Cristophe enters, return up to one target creature card with mana value 3 or less from your graveyard to the battlefield. Then put a +1/+1 counter on General Leo Cristophe for each creature you control."),
    )
}
