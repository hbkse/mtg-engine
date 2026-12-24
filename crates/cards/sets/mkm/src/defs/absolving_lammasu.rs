use crate::ids::ABSOLVING_LAMMASU;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Absolving Lammasu: Flying
// When this creature enters, all suspected creatures are no longer suspected.
// When this creature dies, you gain 3 life and suspect up to one target creature an opponent controls. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABSOLVING_LAMMASU, "Absolving Lammasu", "{4}{W}", &["Lammasu"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::Suspect {
                what: Objects::Matching(ObjectFilter::creature().suspected(true)),
                suspected: false,
            })
            .with_text("When this creature enters, all suspected creatures are no longer suspected."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::creature().opponent_controls().optional()],
                Effect::seq(vec![
                    Effect::gain_life(3),
                    Effect::suspect(Objects::Target(0)),
                ]),
            )
            .with_text("When this creature dies, you gain 3 life and suspect up to one target creature an opponent controls. (A suspected creature has menace and can't block.)"),
        )
}
