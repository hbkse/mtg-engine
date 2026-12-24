use crate::helpers::*;
use crate::ids::ORIGIN_OF_CAPTAIN_AMERICA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Origin of Captain America: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Put a +1/+1 counter on target creature you control. It gains first strike and vigilance until end of turn.
// II — Create a colorless Equipment artifact token named Sturdy Shield with "Equipped creature gets +1/+2" and equip {2}.
// III — Tap up to one target creature and put a stun counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        ORIGIN_OF_CAPTAIN_AMERICA,
        "Origin of Captain America",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
            ]),
        )
        .with_text("I — Put a +1/+1 counter on target creature you control. It gains first strike and vigilance until end of turn."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::create_tokens(token("msc", token_ids::STURDY_SHIELD), 1),
        )
        .with_text("II — Create a colorless Equipment artifact token named Sturdy Shield with \"Equipped creature gets +1/+2\" and equip {2}."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::creature().optional()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("III — Tap up to one target creature and put a stun counter on it."),
    )
}
