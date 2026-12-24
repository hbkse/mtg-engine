use crate::ids::WAVE_OF_TERROR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Wave of Terror: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your draw step, destroy each creature with mana value equal to the number of age counters on this enchantment. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAVE_OF_TERROR, "Wave of Terror", "{2}{B}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::You),
                vec![],
                Effect::destroy_no_regeneration(Objects::Matching(
                    ObjectFilter::creature().mana_value_amount(Amount::age_counters()),
                )),
            )
            .with_text("At the beginning of your draw step, destroy each creature with mana value equal to the number of age counters on this enchantment. They can't be regenerated."),
        )
}
