use crate::helpers::*;
use crate::ids::PATRIOT_SHIELD_WIELDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Patriot, Shield Wielder: {2}, {T}: Another target creature you control gets +2/+0 and gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRIOT_SHIELD_WIELDER,
        "Patriot, Shield Wielder",
        "{1}{W}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            pump_and_grant(0, 2, 0, Keyword::Hexproof),
        )
        .with_text("{2}, {T}: Another target creature you control gets +2/+0 and gains hexproof until end of turn."),
    )
}
