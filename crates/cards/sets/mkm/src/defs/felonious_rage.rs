use crate::helpers::*;
use crate::ids::FELONIOUS_RAGE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Felonious Rage: Target creature you control gets +2/+0 and gains haste until end of turn. When that creature dies this turn, create a 2/2 white and blue Detective creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FELONIOUS_RAGE, "Felonious Rage", "{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_keyword(Objects::Target(0), Haste),
            // Rule 603.7b: a delayed trigger lasting this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::create_tokens(token("mkm", token_ids::DETECTIVE), 1),
            )
            .this_turn(),
        ]),
    )
}
