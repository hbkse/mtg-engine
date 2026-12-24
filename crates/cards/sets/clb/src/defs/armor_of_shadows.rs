use crate::ids::ARMOR_OF_SHADOWS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Armor of Shadows: Until end of turn, target creature gets +1/+0 and gains indestructible. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARMOR_OF_SHADOWS, "Armor of Shadows", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
