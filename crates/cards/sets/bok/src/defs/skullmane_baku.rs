use crate::helpers::*;
use crate::ids::SKULLMANE_BAKU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Skullmane Baku: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// {1}, {T}, Remove X ki counters from this creature: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::creature(SKULLMANE_BAKU, "Skullmane Baku", "{3}{B}{B}", &["Spirit"], 2, 1)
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
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap, Cost::RemoveXCounters(named("ki"))], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: x(), toughness: x() }).with_text("{1}, {T}, Remove X ki counters from this creature: Target creature gets -X/-X until end of turn."))
}
