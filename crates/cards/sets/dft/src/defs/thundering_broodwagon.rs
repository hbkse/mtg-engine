use crate::helpers::*;
use crate::ids::THUNDERING_BROODWAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thundering Broodwagon: Reach, menace
// When this Vehicle enters, destroy target nonland permanent an opponent controls with mana value 4 or less.
// Crew 3
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDERING_BROODWAGON, "Thundering Broodwagon", "{2}{B}{B}{G}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_keywords(&[Keyword::Reach, Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    nonland_permanent().opponent_controls().max_mana_value(4),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this Vehicle enters, destroy target nonland permanent an opponent controls with mana value 4 or less."),
        )
        .with_ability(Ability::crew(3))
        .with_ability(Ability::cycling("{2}"))
}
