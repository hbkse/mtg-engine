use crate::helpers::opponents_creature;
use crate::ids::LAMENTATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lamentation: When this creature enters, destroy target creature an opponent controls. You gain 3 life.
// Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMENTATION,
        "Lamentation",
        "{5}{B}",
        &["Elemental", "Incarnation"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::gain_life(3),
            ]),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls. You gain 3 life."),
    )
    .with_ability(Ability::encore("{6}{B}{B}"))
}
