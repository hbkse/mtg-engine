use crate::helpers::*;
use crate::ids::KOLOTH_TRIBBLE_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Koloth, Tribble Hunter: At the beginning of your end step, each player creates two 1/1 white Tribble creature tokens with "This token can't block."
// All Tribbles get +1/+0 and are goaded. (They attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    // Any permanent of the subtype is a Tribble.
    let tribbles = || ObjectFilter::permanent().subtype("Tribble");
    CardDefinition::creature(
        KOLOTH_TRIBBLE_HUNTER,
        "Koloth, Tribble Hunter",
        "{3}{R}",
        &["Klingon", "Warrior", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::EachPlayer,
                token("trc", token_ids::TRIBBLE),
                Amount::Fixed(2),
            ),
        )
        .with_text("At the beginning of your end step, each player creates two 1/1 white Tribble creature tokens with \"This token can't block.\""),
    )
    .with_ability(Ability::anthem(tribbles(), 1, 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: tribbles(),
        restriction: Restriction::Goaded,
    }))
}
