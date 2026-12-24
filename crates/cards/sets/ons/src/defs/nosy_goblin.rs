use crate::ids::NOSY_GOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nosy Goblin: {T}, Sacrifice this creature: Destroy target face-down creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOSY_GOBLIN, "Nosy Goblin", "{2}{R}", &["Goblin"], 2, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().face_down(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Destroy target face-down creature."),
    )
}
