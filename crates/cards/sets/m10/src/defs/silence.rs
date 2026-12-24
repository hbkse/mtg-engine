use crate::ids::SILENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Silence: Your opponents can't cast spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILENCE, "Silence", "{W}").spell(
        vec![],
        // Rule 101.2: a "can't" for the rest of the turn.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        })]),
    )
}
