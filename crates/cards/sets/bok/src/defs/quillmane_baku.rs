use crate::helpers::*;
use crate::ids::QUILLMANE_BAKU;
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

// Quillmane Baku: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// {1}, {T}, Remove X ki counters from this creature: Return target creature with mana value X or less to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUILLMANE_BAKU, "Quillmane Baku", "{4}{U}", &["Spirit"], 3, 3)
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
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap, Cost::RemoveXCounters(named("ki"))], vec![TargetSpec::object(ObjectFilter::creature().max_mana_value_amount(Amount::X))], Effect::ReturnToHand(Objects::Target(0))).with_text("{1}, {T}, Remove X ki counters from this creature: Return target creature with mana value X or less to its owner's hand."))
}
