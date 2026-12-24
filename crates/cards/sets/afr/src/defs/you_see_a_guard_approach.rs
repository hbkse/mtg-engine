use crate::helpers::*;
use crate::ids::YOU_SEE_A_GUARD_APPROACH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// You See a Guard Approach: Choose one —
// • Distract the Guard — Tap target creature.
// • Hide — Target creature you control gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_SEE_A_GUARD_APPROACH, "You See a Guard Approach", "{U}").modal(
        vec![
            (
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(creatures_you_control())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            ),
        ],
    )
}
