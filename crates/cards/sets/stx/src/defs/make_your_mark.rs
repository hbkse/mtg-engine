use crate::helpers::*;
use crate::ids::MAKE_YOUR_MARK;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Make Your Mark: Target creature gets +1/+0 until end of turn. When that creature dies this turn, create a 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAKE_YOUR_MARK, "Make Your Mark", "{R/W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::LeavesBattlefield {
                    target: Objects::Target(0),
                    to_graveyard: true,
                    to_exile: false,
                    elsewhere: false,
                },
                Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
            )
            .this_turn(),
        ]),
    )
}
