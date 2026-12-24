use crate::ids::HALO_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Halo Hunter: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// When this creature enters, destroy target Angel.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALO_HUNTER, "Halo Hunter", "{2}{B}{B}{B}", &["Demon"], 6, 3)
        .with_keywords(&[Keyword::Intimidate])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Angel"),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target Angel."),
        )
}
