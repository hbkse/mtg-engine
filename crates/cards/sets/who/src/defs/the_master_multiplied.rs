use crate::helpers::*;
use crate::ids::THE_MASTER_MULTIPLIED;
use mtg_engine_core::ability::{Ability, Causes, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// The Master, Multiplied: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token that's a copy of this creature that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// The "legend rule" doesn't apply to creature tokens you control.
// Triggered abilities you control can't cause you to sacrifice or exile creature tokens you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MASTER_MULTIPLIED,
        "The Master, Multiplied",
        "{4}{B}{R}",
        &["Time Lord", "Rogue"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::myriad())
    .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
        filter: creatures_you_control().token(true),
    }))
    .with_ability(Ability::Static(StaticAbility::CantCauseYouTo {
        causes: Causes::YourTriggeredAbilities,
        discard: false,
        sacrifice: true,
        exile: true,
        objects: Some(creatures_you_control().token(true)),
    }))
}
