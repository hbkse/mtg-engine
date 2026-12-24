use crate::helpers::*;
use crate::ids::FOOT_ELITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Foot Elite: Whenever this creature attacks, another target creature you control gets +1/+0 and gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOOT_ELITE, "Foot Elite", "{2}{W/B}", &["Human", "Ninja"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control().other())],
                pump_and_grant(0, 1, 0, Keyword::Indestructible),
            )
            .with_text("Whenever this creature attacks, another target creature you control gets +1/+0 and gains indestructible until end of turn."),
        )
}
