use crate::helpers::*;
use crate::ids::SOLID_GROUND;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Solid Ground: When this enchantment enters, earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOLID_GROUND, "Solid Ground", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![land_you_control()],
                Effect::earthbend(0, 3),
            )
            .with_text("When this enchantment enters, earthbend 3."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                ObjectFilter::permanent().you_control(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::plus(1),
        }))
}
