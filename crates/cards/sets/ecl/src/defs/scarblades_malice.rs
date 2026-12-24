use crate::helpers::*;
use crate::ids::SCARBLADES_MALICE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Scarblade's Malice: Target creature you control gains deathtouch and lifelink until end of turn. When that creature dies this turn, create a 2/2 black and green Elf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCARBLADES_MALICE, "Scarblade's Malice", "{B}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::create_tokens(token("ecl", token_ids::ELF_2_2_BLACK_GREEN), 1),
            )
            .this_turn(),
        ]),
    )
}
