use crate::helpers::*;
use crate::ids::BRIBE_TAKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bribe Taker: Trample
// When this creature enters, for each kind of counter on permanents you control, you may put your choice of a +1/+1 counter or a counter of that kind on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRIBE_TAKER, "Bribe Taker", "{5}{G}", &["Rhino", "Warrior"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::MayCounterForEachKindAmong {
                among: ObjectFilter::permanent().you_control(),
                onto: Objects::This,
                or: CounterKind::PlusOnePlusOne,
            })
            .with_text("When this creature enters, for each kind of counter on permanents you control, you may put your choice of a +1/+1 counter or a counter of that kind on this creature."),
        )
}
