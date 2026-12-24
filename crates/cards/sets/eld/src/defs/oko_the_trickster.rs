use crate::helpers::*;
use crate::ids::OKO_THE_TRICKSTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oko, the Trickster: +1: Put two +1/+1 counters on up to one target creature you control.
// 0: Until end of turn, Oko becomes a copy of target creature you control. Prevent all damage that would be dealt to him this turn.
// −7: Until end of turn, each creature you control has base power and toughness 10/10 and gains trample.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        OKO_THE_TRICKSTER,
        "Oko, the Trickster",
        "{4}{G}{U}",
        "Oko",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("+1: Put two +1/+1 counters on up to one target creature you control."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
                // Rule 615.1a: for the turn.
                // A prevention effect of the resolved ability, not an ability of
                // the planeswalker (it survives "loses all abilities").
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("0: Until end of turn, Oko becomes a copy of target creature you control. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::Matching(creatures_you_control()),
                    Amount::Fixed(10),
                    Amount::Fixed(10),
                    true,
                ),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]),
        )
        .with_text("−7: Until end of turn, each creature you control has base power and toughness 10/10 and gains trample."),
    )
}
