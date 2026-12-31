use crate::helpers::*;
use crate::ids::TOTENTANZ_SWARM_PIPER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Totentanz, Swarm Piper: Whenever Totentanz or another nontoken creature you control dies, create a 1/1 black Rat creature token with "This token can't block."
// {1}{B}: Target attacking Rat you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOTENTANZ_SWARM_PIPER,
        "Totentanz, Swarm Piper",
        "{1}{B}{R}",
        &["Human", "Warlock", "Bard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().token(false),
                ]),
            ),
            vec![],
            Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        )
        .with_text("Whenever Totentanz or another nontoken creature you control dies, create a 1/1 black Rat creature token with \"This token can't block.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Rat").you_control().attacking(),
            )],
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
        )
        .with_text("{1}{B}: Target attacking Rat you control gains deathtouch until end of turn."),
    )
}
