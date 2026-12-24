use crate::helpers::*;
use crate::ids::AJANI_STEADFAST;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ajani Steadfast: +1: Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance, and lifelink.
// −2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control.
// −7: You get an emblem with "If a source would deal damage to you or a planeswalker you control, prevent all but 1 of that damage."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(AJANI_STEADFAST, "Ajani Steadfast", "{3}{W}", "Ajani", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::pump(0, 1, 1),
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                ]),
            )
            .with_text("+1: Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance, and lifelink."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                    put_counters(
                        Objects::Matching(planeswalkers_you_control().other()),
                        CounterKind::Loyalty,
                        1,
                    ),
                ]),
            )
            .with_text("−2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                // Rules 114.2 / 615.10: an emblem with a prevention shield
                // that leaves 1 of each damage.
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::Static(StaticAbility::Prevent {
                        combat: None,
                        to: Some(planeswalkers_you_control()),
                        to_player: Some(Who::You),
                        from: None,
                        amount: PreventionAmount::AllBut(1),
                        then: None,
                    })],
                },
            )
            .with_text("−7: You get an emblem with \"If a source would deal damage to you or a planeswalker you control, prevent all but 1 of that damage.\""),
        )
}
