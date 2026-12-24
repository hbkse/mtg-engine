use crate::helpers::*;
use crate::ids::SAMITE_PILGRIM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Samite Pilgrim: Domain — {T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAMITE_PILGRIM, "Samite Pilgrim", "{1}{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                DamageShield::to(DamageTo::Target(0)).next(domain()).effect(),
            )
            .with_text("Domain — {T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of basic land types among lands you control."),
        )
}
