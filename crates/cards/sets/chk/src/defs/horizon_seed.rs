use crate::helpers::*;
use crate::ids::HORIZON_SEED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Horizon Seed: Whenever you cast a Spirit or Arcane spell, regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORIZON_SEED, "Horizon Seed", "{4}{W}", &["Spirit"], 2, 1)
        .with_ability(
            Ability::triggered(
                you_cast_spirit_or_arcane(),
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("Whenever you cast a Spirit or Arcane spell, regenerate target creature."),
        )
}
