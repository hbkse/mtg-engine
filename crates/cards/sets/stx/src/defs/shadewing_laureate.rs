use crate::helpers::*;
use crate::ids::SHADEWING_LAUREATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shadewing Laureate: Flying
// Whenever another creature you control with flying dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADEWING_LAUREATE, "Shadewing Laureate", "{W}{W/B}{B}", &["Human", "Warlock"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    creatures_you_control()
                        .with_keyword(Keyword::Flying)
                        .other(),
                ),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Whenever another creature you control with flying dies, put a +1/+1 counter on target creature you control."),
        )
}
