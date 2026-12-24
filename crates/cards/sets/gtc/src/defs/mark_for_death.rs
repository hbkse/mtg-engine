use crate::helpers::*;
use crate::ids::MARK_FOR_DEATH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mark for Death: Target creature an opponent controls blocks this turn if able. Untap that creature. Other creatures that player controls can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARK_FOR_DEATH, "Mark for Death", "{3}{R}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![
            // Rule 509.1c: a requirement for this turn's declaration.
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
            Effect::Untap(Objects::Target(0)),
            // Rules 611.2c / 608.2h: a rule for the rest of the turn, so it
            // covers creatures that player gains control of later; "that
            // player" and the target are the ones chosen as it resolves.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature()
                    .controlled_by_target_or_its_controller(0)
                    .other_than_target(0),
                restriction: Restriction::CantBlock,
            })]),
        ]),
    )
}
