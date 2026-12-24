use crate::ids::FANATICAL_DEVOTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fanatical Devotion: Sacrifice a creature: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FANATICAL_DEVOTION, "Fanatical Devotion", "{2}{W}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::creature().you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice a creature: Regenerate target creature."),
    )
}
