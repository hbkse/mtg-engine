use crate::helpers::*;
use crate::ids::VOICE_OF_VICTORY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Voice of Victory: Mobilize 2 (Whenever this creature attacks, create two tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
// Your opponents can't cast spells during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICE_OF_VICTORY,
        "Voice of Victory",
        "{1}{W}",
        &["Human", "Bard"],
        1,
        3,
    )
    .with_ability(Ability::mobilize(2))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
