use crate::helpers::*;
use crate::ids::BARKHIDE_TROLL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Barkhide Troll: This creature enters with a +1/+1 counter on it.
// {1}, Remove a +1/+1 counter from this creature: This creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARKHIDE_TROLL, "Barkhide Troll", "{G}{G}", &["Troll"], 2, 2)
        // Rule 614.1c: it enters with the counter.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Hexproof),
            )
            .with_text("{1}, Remove a +1/+1 counter from this creature: This creature gains hexproof until end of turn."),
        )
}
