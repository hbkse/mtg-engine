use crate::helpers::*;
use crate::ids::COMBINE_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Combine Guildmage: {1}{G}, {T}: This turn, each creature you control enters with an additional +1/+1 counter on it.
// {1}{U}, {T}: Move a +1/+1 counter from target creature you control onto another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBINE_GUILDMAGE,
        "Combine Guildmage",
        "{G}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: creatures_you_control(),
                },
                instead: Instead::EntersWithCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            })]),
        )
        .with_text("{1}{G}, {T}: This turn, each creature you control enters with an additional +1/+1 counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(creatures_you_control()).different_from_target(0),
            ],
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::Target(1),
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{1}{U}, {T}: Move a +1/+1 counter from target creature you control onto another target creature you control."),
    )
}
