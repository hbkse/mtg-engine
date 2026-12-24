use crate::helpers::*;
use crate::ids::COALITION_RELIC;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::turn::Step;

// Coalition Relic: {T}: Add one mana of any color.
// {T}: Put a charge counter on this artifact.
// At the beginning of your first main phase, remove all charge counters from this artifact. Add one mana of any color for each charge counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COALITION_RELIC, "Coalition Relic", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::RemoveAllCounters(Objects::This).named("counters"),
                    Effect::produce(ManaProduce::AnyCombination {
                        count: Amount::named("counters"),
                        options: all_colors(),
                        colors_of: None,
                    }),
                ]),
            )
            .with_text("At the beginning of your first main phase, remove all charge counters from this artifact. Add one mana of any color for each charge counter removed this way."),
        )
}
