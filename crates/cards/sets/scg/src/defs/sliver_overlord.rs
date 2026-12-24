use crate::helpers::*;
use crate::ids::SLIVER_OVERLORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sliver Overlord: {3}: Search your library for a Sliver card, reveal that card, put it into your hand, then shuffle.
// {3}: Gain control of target Sliver. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIVER_OVERLORD,
        "Sliver Overlord",
        "{W}{U}{B}{R}{G}",
        &["Sliver", "Mutant"],
        7,
        7,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::search_library(library_card("Sliver"), 1, CardDestination::Hand),
        )
        .with_text("{3}: Search your library for a Sliver card, reveal that card, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(of_type("Sliver"))],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("{3}: Gain control of target Sliver."),
    )
}
