use crate::helpers::*;
use crate::ids::EATER_OF_HOPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eater of Hope: Flying
// {B}, Sacrifice another creature: Regenerate this creature.
// {2}{B}, Sacrifice two other creatures: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EATER_OF_HOPE,
        "Eater of Hope",
        "{5}{B}{B}",
        &["Demon"],
        6,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Sacrifice another creature: Regenerate this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::sacrifice_permanents(creatures_you_control().other(), 2, vec![]),
            ],
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}, Sacrifice two other creatures: Destroy target creature."),
    )
}
