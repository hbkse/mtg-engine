use crate::ids::OGRE_RECLUSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Ogre Recluse: Whenever a player casts a spell, tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_RECLUSE,
        "Ogre Recluse",
        "{3}{R}",
        &["Ogre", "Warrior"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::Tap(Objects::This),
        )
        .with_text("Whenever a player casts a spell, tap this creature."),
    )
}
