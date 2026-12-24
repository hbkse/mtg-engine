use crate::ids::DAKMOR_LANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dakmor Lancer: When this creature enters, destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAKMOR_LANCER,
        "Dakmor Lancer",
        "{4}{B}{B}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target nonblack creature."),
    )
}
