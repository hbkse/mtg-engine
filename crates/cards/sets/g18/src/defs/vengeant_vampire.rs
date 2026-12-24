use crate::helpers::*;
use crate::ids::VENGEANT_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vengeant Vampire: Lifelink
// When this creature dies, destroy target creature an opponent controls and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEANT_VAMPIRE,
        "Vengeant Vampire",
        "{4}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(4),
            ]),
        )
        .with_text("When this creature dies, destroy target creature an opponent controls and you gain 4 life."),
    )
}
