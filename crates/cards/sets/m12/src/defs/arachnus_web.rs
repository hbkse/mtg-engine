use crate::ids::ARACHNUS_WEB;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Arachnus Web: Enchant creature. Enchanted creature can't attack or block,
// and its activated abilities can't be activated. At the beginning of the
// end step, if enchanted creature's power is 4 or greater, destroy this
// Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARACHNUS_WEB,
        "Arachnus Web",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Rules 602.5 / 101.2: mana abilities included.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(ObjectFilter::attached())))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::creature().min_power(4),
            },
            vec![],
            Effect::Destroy(Objects::This),
        )
        .with_text("At the beginning of the end step, if enchanted creature's power is 4 or greater, destroy this Aura."),
    )
}
