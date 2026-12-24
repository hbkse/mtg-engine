use crate::helpers::*;
use crate::ids::JENNIKA_BAD_APPLE_BIG_SISTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jennika, Bad Apple Big Sister: When Jennika enters, create a 2/2 red Mutant creature token.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENNIKA_BAD_APPLE_BIG_SISTER,
        "Jennika, Bad Apple Big Sister",
        "{4}{W}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTANT_2_2_RED), 1),
        )
        .with_text("When Jennika enters, create a 2/2 red Mutant creature token."),
    )
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
