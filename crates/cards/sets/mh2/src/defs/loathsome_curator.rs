use crate::ids::LOATHSOME_CURATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loathsome Curator: Exploit (When this creature enters, you may sacrifice a creature.)
// Menace
// When this creature exploits a creature, destroy target creature you don't control with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOATHSOME_CURATOR, "Loathsome Curator", "{4}{B}", &["Gorgon", "Wizard"], 5, 4)
        .with_ability(Ability::exploit())
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls().max_mana_value(3),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature exploits a creature, destroy target creature you don't control with mana value 3 or less."),
        )
}
