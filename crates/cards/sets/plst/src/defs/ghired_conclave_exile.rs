use crate::helpers::token;
use crate::ids::GHIRED_CONCLAVE_EXILE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghired, Conclave Exile: When Ghired enters, create a 4/4 green Rhino creature token with trample.
// Whenever Ghired attacks, populate. The token enters tapped and attacking. (To populate, create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHIRED_CONCLAVE_EXILE,
        "Ghired, Conclave Exile",
        "{2}{R}{G}{W}",
        &["Human", "Shaman"],
        2,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("c19", token_ids::RHINO), 1))
            .with_text("When Ghired enters, create a 4/4 green Rhino creature token with trample."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::populate_tapped_and_attacking(),
        )
        .with_text("Whenever Ghired attacks, populate. The token enters tapped and attacking."),
    )
}
