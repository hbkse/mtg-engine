use crate::helpers::*;
use crate::ids::WAXMANE_BAKU;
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

// Waxmane Baku: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// {1}, Remove X ki counters from this creature: Tap X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAXMANE_BAKU, "Waxmane Baku", "{2}{W}", &["Spirit"], 2, 2)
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
.with_ability(Ability::activated(vec![mana("{1}"), Cost::RemoveXCounters(named("ki"))], vec![TargetSpec::creature().exactly(Amount::X)], Effect::Tap(Objects::EachTarget)).with_text("{1}, Remove X ki counters from this creature: Tap X target creatures."))
}
