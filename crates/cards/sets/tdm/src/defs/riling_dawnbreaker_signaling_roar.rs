use crate::helpers::*;
use crate::ids::RILING_DAWNBREAKER_SIGNALING_ROAR;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::{Flying, Vigilance};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Riling Dawnbreaker: Flying, vigilance
// At the beginning of combat on your turn, another target creature you control gets +1/+0 until end of turn.
// // Signaling Roar: Create a 2/2 white Soldier creature token. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RILING_DAWNBREAKER_SIGNALING_ROAR,
        "Riling Dawnbreaker",
        "{4}{W}",
        &["Dragon"],
        3,
        4,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            Effect::pump(0, 1, 0),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gets +1/+0 until end of turn."),
    )
    .with_omen(
        CardDefinition::sorcery(
            RILING_DAWNBREAKER_SIGNALING_ROAR,
            "Signaling Roar",
            "{1}{W}",
        )
        .with_subtypes(&["Omen"])
        .spell(
            vec![],
            Effect::create_tokens(token("tdm", token_ids::SOLDIER_2_2_WHITE), 1),
        ),
    )
}
