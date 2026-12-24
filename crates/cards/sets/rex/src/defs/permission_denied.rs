use crate::helpers::*;
use crate::ids::PERMISSION_DENIED;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Permission Denied: Counter target noncreature spell. Your opponents can't cast noncreature spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERMISSION_DENIED, "Permission Denied", "{W}{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 101.2: a "can't" for the rest of the turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
                spells: noncreature_spell(),
                casters: Who::Opponent,
            })]),
        ]),
    )
}
