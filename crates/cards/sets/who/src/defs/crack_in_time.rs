use crate::helpers::*;
use crate::ids::CRACK_IN_TIME;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Crack in Time: Vanishing 3 (This enchantment enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this enchantment enters and at the beginning of your first main phase, exile target creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRACK_IN_TIME, "Crack in Time", "{3}{W}")
    .vanishing(Some(3))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::step_begins(Step::PrecombatMain, Who::You),
            ]),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Exile { what: Objects::Target(0), until_source_leaves: true },
        )
        .with_text("When this enchantment enters and at the beginning of your first main phase, exile target creature an opponent controls until this enchantment leaves the battlefield."),
    )
}
