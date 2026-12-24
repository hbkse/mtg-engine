use crate::ids::BOLTBENDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Boltbender: Disguise {1}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, you may choose new targets for any number of other spells and/or abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLTBENDER,
        "Boltbender",
        "{3}{R}",
        &["Goblin", "Wizard"],
        4,
        2,
    )
    .with_ability(Ability::disguise("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            // Rule 115.7d: asked for each; keeping its targets is not
            // choosing it.
            Effect::ForEachObject {
                what: Objects::OnStack {
                    spells: Some(ObjectFilter::spell()),
                    abilities: Some(Who::Any),
                },
                effect: Box::new(Effect::ChangeAnyTargetsOfTarget {
                    target: Objects::Affected,
                }),
            },
        )
        .with_text("When this creature is turned face up, you may choose new targets for any number of other spells and/or abilities."),
    )
}
