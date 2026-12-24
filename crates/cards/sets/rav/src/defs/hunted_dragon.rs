use crate::helpers::*;
use crate::ids::HUNTED_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunted Dragon: Flying, haste
// When this creature enters, target opponent creates three 2/2 white Knight creature tokens with first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTED_DRAGON,
        "Hunted Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("rav", token_ids::KNIGHT_2_2_WHITE_FIRST_STRIKE),
                Amount::Fixed(3),
            ),
        )
        .with_text("When this creature enters, target opponent creates three 2/2 white Knight creature tokens with first strike."),
    )
}
