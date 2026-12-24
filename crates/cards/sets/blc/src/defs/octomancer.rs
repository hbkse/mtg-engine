use crate::helpers::*;
use crate::ids::OCTOMANCER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Octomancer: Gift an Octopus (You may promise an opponent a gift as you cast this spell. If you do, when it enters, they create an 8/8 blue Octopus creature token.)
// At the beginning of each end step, create a token that's a copy of target creature token that entered the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OCTOMANCER, "Octomancer", "{3}{G}{U}", &["Frog", "Druid"], 3, 3)
        .gift(Gift::Octopus)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![TargetSpec::object(
                    ObjectFilter::creature().token(true).entered_zone_this_turn(),
                )],
                token_copy(Objects::Target(0), Default::default()),
            )
            .with_text("At the beginning of each end step, create a token that's a copy of target creature token that entered the battlefield this turn."),
        )
}
