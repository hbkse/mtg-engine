use crate::helpers::*;
use crate::ids::THE_HOWLING_COMMANDOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Howling Commandos: {5}: Creatures you control get +1/+1 until end of turn. Soldiers you control gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_HOWLING_COMMANDOS,
        "The Howling Commandos",
        "{1}{W}",
        &["Human", "Soldier", "Hero"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::permanent().you_control().subtype("Soldier")),
                    Keyword::Vigilance,
                ),
            ]),
        )
        .with_text("{5}: Creatures you control get +1/+1 until end of turn. Soldiers you control gain vigilance until end of turn."),
    )
}
