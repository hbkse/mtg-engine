use crate::helpers::*;
use crate::ids::ORIGIN_OF_THE_HULK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Origin of the Hulk: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 green and white Citizen creature token.
// II — Put two +1/+1 counters on target creature you control.
// III — Target creature you control gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_THE_HULK, "Origin of the Hulk", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("msc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
            )
            .with_text("I — Create a 1/1 green and white Citizen creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("II — Put two +1/+1 counters on target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control()],
                pump_and_grant(0, 3, 3, Keyword::Trample),
            )
            .with_text(
                "III — Target creature you control gets +3/+3 and gains trample until end of turn.",
            ),
        )
}
