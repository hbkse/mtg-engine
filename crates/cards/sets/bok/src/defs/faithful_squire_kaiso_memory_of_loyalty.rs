use crate::helpers::*;
use crate::ids::FAITHFUL_SQUIRE_KAISO_MEMORY_OF_LOYALTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Faithful Squire: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.
// // Kaiso, Memory of Loyalty: Flying
// Remove a ki counter from Kaiso: Prevent all damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAITHFUL_SQUIRE_KAISO_MEMORY_OF_LOYALTY, "Faithful Squire", "{1}{W}{W}", &["Human", "Soldier"], 2, 2)
.with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Spirit"),
                    ObjectFilter::spell().subtype("Arcane"),
                ]),
            ),
            vec![],
            Effect::Optional { effect: Box::new(put_counters(Objects::This, named("ki"), 1)) },
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature."),
    )
.with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("ki")) },
                n: 2,
            },
            vec![],
            Effect::Optional { effect: Box::new(Effect::Flip(Objects::This)) },
        )
        .with_text("At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it."),
    )
.flips_into(CardDefinition::creature(FAITHFUL_SQUIRE_KAISO_MEMORY_OF_LOYALTY, "Kaiso, Memory of Loyalty", "", &["Spirit"], 3, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("ki"), count: 1 }], vec![TargetSpec::creature()], DamageShield::to(DamageTo::Target(0)).effect()).with_text("Remove a ki counter from Kaiso: Prevent all damage that would be dealt to target creature this turn.")))
}
