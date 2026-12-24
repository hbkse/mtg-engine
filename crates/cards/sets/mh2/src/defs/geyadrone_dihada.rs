use crate::helpers::{creature_or_planeswalker, drain, named, put_counters};
use crate::ids::GEYADRONE_DIHADA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geyadrone Dihada: Protection from permanents with corruption counters on them
// +1: Each opponent loses 2 life and you gain 2 life. Put a corruption counter on up to one other target creature or planeswalker.
// −3: Gain control of target creature or planeswalker until end of turn. Untap it and put a corruption counter on it. It gains haste until end of turn.
// −7: Gain control of each permanent with a corruption counter on it.
pub fn card() -> CardDefinition {
    let corrupted = || ObjectFilter::permanent().with_counter(named("corruption"));
    let corrupt = || put_counters(Objects::Target(0), named("corruption"), 1);
    CardDefinition::planeswalker(GEYADRONE_DIHADA, "Geyadrone Dihada", "{1}{U}{B}{R}", "Dihada", 4)
        .legendary()
        .with_ability(Ability::ProtectionFrom(corrupted()))
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::object(creature_or_planeswalker().other()).optional()],
                Effect::seq(vec![drain(2), corrupt()]),
            )
            .with_text("+1: Each opponent loses 2 life and you gain 2 life. Put a corruption counter on up to one other target creature or planeswalker."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::object(creature_or_planeswalker())],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    corrupt(),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("−3: Gain control of target creature or planeswalker until end of turn. Untap it and put a corruption counter on it. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::GainControl {
                    what: Objects::Matching(corrupted()),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("−7: Gain control of each permanent with a corruption counter on it."),
        )
}
