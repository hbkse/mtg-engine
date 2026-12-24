use crate::helpers::*;
use crate::ids::GRAYPELT_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Graypelt Hunter: Trample
// Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAYPELT_HUNTER, "Graypelt Hunter", "{3}{G}", &["Human", "Warrior", "Ally"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
                },
            )
            .with_text("Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature."),
        )
}
