use crate::helpers::*;
use crate::ids::LAKE_TOWN_TOYMAKER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Lake-town Toymaker: At the beginning of combat on your turn, if you've drawn two or more cards this turn, another target creature you control gets +3/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAKE_TOWN_TOYMAKER,
        "Lake-town Toymaker",
        "{3}{W}",
        &["Human", "Artificer"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::AmountAtLeast {
                amount: Amount::cards_drawn_this_turn(),
                n: 2,
            },
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::gain_keyword(Objects::Target(0), FirstStrike),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you've drawn two or more cards this turn, another target creature you control gets +3/+0 and gains first strike until end of turn."),
    )
}
