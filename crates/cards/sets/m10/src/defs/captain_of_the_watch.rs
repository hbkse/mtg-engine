use crate::helpers::*;
use crate::ids::CAPTAIN_OF_THE_WATCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Captain of the Watch: Vigilance (Attacking doesn't cause this creature to tap.)
// Other Soldier creatures you control get +1/+1 and have vigilance.
// When this creature enters, create three 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_OF_THE_WATCH,
        "Captain of the Watch",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Soldier").other(),
        1,
        1,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Soldier").other(),
        Vigilance,
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m10", token_ids::SOLDIER_1_1_WHITE),
            3,
        ))
        .with_text("When this creature enters, create three 1/1 white Soldier creature tokens."),
    )
}
