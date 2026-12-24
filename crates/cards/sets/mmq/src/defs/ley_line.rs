use crate::helpers::*;
use crate::ids::LEY_LINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Ley Line: At the beginning of each player's upkeep, that player may put a +1/+1 counter on target creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEY_LINE, "Ley Line", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![TargetSpec::creature()],
            // They choose it (603.3d), decide, and put the counter (122.6).
            Effect::performed_by(
                PlayerRef::Triggering,
                Effect::Optional {
                    effect: Box::new(plus_one_counter(Objects::Target(0))),
                },
            ),
        )
        .targets_chosen_by(PlayerRef::Triggering)
        .with_text("At the beginning of each player's upkeep, that player may put a +1/+1 counter on target creature of their choice."),
    )
}
