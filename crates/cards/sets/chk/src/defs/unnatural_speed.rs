use crate::ids::UNNATURAL_SPEED;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Unnatural Speed: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNNATURAL_SPEED, "Unnatural Speed", "{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Haste),
        )
}
