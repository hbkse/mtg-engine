use crate::ids::SKOA_EMBERMAGE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skoa, Embermage: When Skoa enters, it deals 4 damage to any target.
// Grandeur — Discard another card named Skoa, Embermage, Sacrifice two Mountains: Skoa deals 4 damage to any target.
pub fn card() -> CardDefinition {
    let mountain = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain"));
    CardDefinition::creature(
        SKOA_EMBERMAGE,
        "Skoa, Embermage",
        "{4}{R}{R}",
        &["Goblin", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("When Skoa enters, it deals 4 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::DiscardMatching(ObjectFilter::card_in_hand().named("Skoa, Embermage")),
                mountain(),
                mountain(),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(4, 0),
        )
        .with_text("Grandeur — Discard another card named Skoa, Embermage, Sacrifice two Mountains: Skoa deals 4 damage to any target."),
    )
}
