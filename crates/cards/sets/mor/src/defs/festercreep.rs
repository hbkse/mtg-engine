use crate::helpers::*;
use crate::ids::FESTERCREEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Festercreep: This creature enters with a +1/+1 counter on it.
// {1}{B}, Remove a +1/+1 counter from this creature: All other creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FESTERCREEP, "Festercreep", "{1}{B}", &["Elemental"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{B}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().other()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            )
            .with_text("{1}{B}, Remove a +1/+1 counter from this creature: All other creatures get -1/-1 until end of turn."),
        )
}
