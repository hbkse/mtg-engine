use crate::helpers::*;
use crate::ids::HIVE_MIND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Hive Mind: Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each of those players may choose new targets for their copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIVE_MIND, "Hive Mind", "{5}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, instant_or_sorcery_spell()),
            vec![],
            Effect::CopySpellBy {
                spell: Objects::Triggering,
                copier: PlayerRef::EachOtherThanTriggering,
            },
        )
        .with_text("Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each of those players may choose new targets for their copy."),
    )
}
