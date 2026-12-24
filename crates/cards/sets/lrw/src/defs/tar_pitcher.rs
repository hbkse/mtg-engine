use crate::ids::TAR_PITCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tar Pitcher: {T}, Sacrifice a Goblin: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAR_PITCHER,
        "Tar Pitcher",
        "{3}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin").you_control()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Sacrifice a Goblin: This creature deals 2 damage to any target."),
    )
}
