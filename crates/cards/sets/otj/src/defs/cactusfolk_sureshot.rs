use crate::helpers::*;
use crate::ids::CACTUSFOLK_SURESHOT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Cactusfolk Sureshot: Reach
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// At the beginning of combat on your turn, other creatures you control with power 4 or greater gain trample and haste until end of turn.
pub fn card() -> CardDefinition {
    let big_others = || Objects::Matching(creatures_you_control().other().min_power(4));
    CardDefinition::creature(
        CACTUSFOLK_SURESHOT,
        "Cactusfolk Sureshot",
        "{2}{R}{G}",
        &["Plant", "Mercenary"],
        4,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(big_others(), Trample),
                Effect::gain_keyword(big_others(), Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, other creatures you control with power 4 or greater gain trample and haste until end of turn."),
    )
}
