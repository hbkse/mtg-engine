use crate::helpers::*;
use crate::ids::GOBLIN_DARK_DWELLERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goblin Dark-Dwellers: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, you may cast target instant or sorcery card with mana value 3 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_DARK_DWELLERS,
        "Goblin Dark-Dwellers",
        "{3}{R}{R}",
        &["Goblin"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                instant_or_sorcery_in_your_graveyard().max_mana_value(3),
            )],
            Effect::may_cast(Objects::Target(0), true).exiled_instead_of_graveyard(),
        )
        .with_text("When this creature enters, you may cast target instant or sorcery card with mana value 3 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
    )
}
