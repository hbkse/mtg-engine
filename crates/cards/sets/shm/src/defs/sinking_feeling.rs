use crate::helpers::*;
use crate::ids::SINKING_FEELING;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sinking Feeling: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// Enchanted creature has "{1}, Put a -1/-1 counter on this creature: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SINKING_FEELING,
        "Sinking Feeling",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::PutCounter {
                        counter: CounterKind::MinusOneMinusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("{1}, Put a -1/-1 counter on this creature: Untap this creature."),
        ),
    }))
}
