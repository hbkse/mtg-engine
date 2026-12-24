use crate::ids::BULK_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bulk Up: Double target creature's power until end of turn. Flashback {4}{R}{R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(BULK_UP, "Bulk Up", "{1}{R}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::double_power(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{4}{R}{R}"))
}
