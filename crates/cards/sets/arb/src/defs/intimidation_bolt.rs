use crate::ids::INTIMIDATION_BOLT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Intimidation Bolt: Intimidation Bolt deals 3 damage to target creature. Other creatures can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTIMIDATION_BOLT, "Intimidation Bolt", "{1}{R}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().other_than_target(0),
                restriction: Restriction::CantAttack,
            })]),
        ]),
    )
}
