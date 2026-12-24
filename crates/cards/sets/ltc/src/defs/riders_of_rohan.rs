use crate::helpers::*;
use crate::ids::RIDERS_OF_ROHAN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Riders of Rohan: When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste.
// Dash {4}{R}{W} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDERS_OF_ROHAN,
        "Riders of Rohan",
        "{3}{R}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ltc", token_ids::HUMAN_KNIGHT_2_2_RED),
            2,
        ))
        .with_text("When this creature enters, create two 2/2 red Human Knight creature tokens with trample and haste."),
    )
    .dash("{4}{R}{W}")
}
