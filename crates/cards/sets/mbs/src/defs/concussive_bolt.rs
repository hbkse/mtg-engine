use crate::helpers::*;
use crate::ids::CONCUSSIVE_BOLT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Concussive Bolt: Concussive Bolt deals 4 damage to target player or planeswalker.
// Metalcraft — If you control three or more artifacts, creatures controlled by that player or by that planeswalker's controller can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONCUSSIVE_BOLT, "Concussive Bolt", "{3}{R}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::when(
                metalcraft(),
                // Rule 611.2c doesn't apply to "can't block": it covers
                // creatures that arrive later too.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature()
                        .controlled_by(ControllerFilter::TargetPlayerOrController(0)),
                    restriction: Restriction::CantBlock,
                })]),
            ),
        ]),
    )
}
