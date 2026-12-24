use crate::helpers::*;
use crate::ids::EMBERMAGE_GOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Embermage Goblin: When this creature enters, you may search your library for a card named Embermage Goblin, reveal it, put it into your hand, then shuffle.
// {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERMAGE_GOBLIN,
        "Embermage Goblin",
        "{3}{R}",
        &["Goblin", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(may_search_for_named("Embermage Goblin"))
            .with_text("When this creature enters, you may search your library for a card named Embermage Goblin, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
