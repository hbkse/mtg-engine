use crate::helpers::*;
use crate::ids::BOJUKA_BRIGAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bojuka Brigand: This creature can't block.
// Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOJUKA_BRIGAND, "Bojuka Brigand", "{1}{B}", &["Human", "Warrior", "Ally"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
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
