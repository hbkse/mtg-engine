use crate::helpers::{gained_life_this_turn, token};
use crate::ids::REGNA_THE_REDEEMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Regna, the Redeemer: Partner with Krav, the Unredeemed (When this creature enters, target player may put Krav into their hand from their library, then shuffle.)
// Flying
// At the beginning of each end step, if your team gained life this turn, create two 1/1 white Warrior creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGNA_THE_REDEEMER,
        "Regna, the Redeemer",
        "{5}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Krav, the Unredeemed")
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rule 603.4: checked as the end step begins and again as it
            // resolves.
            gained_life_this_turn(),
            vec![],
            Effect::create_tokens(token("bbd", token_ids::WARRIOR_1_1_WHITE), 2),
        )
        .with_text("At the beginning of each end step, if your team gained life this turn, create two 1/1 white Warrior creature tokens."),
    )
}
