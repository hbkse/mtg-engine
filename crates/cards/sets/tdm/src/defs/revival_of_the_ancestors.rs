use crate::helpers::*;
use crate::ids::REVIVAL_OF_THE_ANCESTORS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Revival of the Ancestors: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create three 1/1 white Spirit creature tokens.
// II — Distribute three +1/+1 counters among one, two, or three target creatures you control.
// III — Creatures you control gain trample and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        REVIVAL_OF_THE_ANCESTORS,
        "Revival of the Ancestors",
        "{1}{W}{B}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("tdm", token_ids::SPIRIT_1_1_WHITE), 3),
        )
        .with_text("I — Create three 1/1 white Spirit creature tokens."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::creature().you_control().divided_among_at_most(3, 3)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("II — Distribute three +1/+1 counters among one, two, or three target creatures you control."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Lifelink),
            ]),
        )
        .with_text("III — Creatures you control gain trample and lifelink until end of turn."),
    )
}
