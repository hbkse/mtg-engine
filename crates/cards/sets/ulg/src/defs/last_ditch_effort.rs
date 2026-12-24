use crate::helpers::*;
use crate::ids::LAST_DITCH_EFFORT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Last-Ditch Effort: Sacrifice any number of creatures. Last-Ditch Effort deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAST_DITCH_EFFORT, "Last-Ditch Effort", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::choose_any_number(PlayerRef::Controller, creatures_you_control())
                .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::named("sacrificed"),
                    what: Aggregate::Count,
                },
            },
        ]),
    )
}
