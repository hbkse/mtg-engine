use crate::helpers::*;
use crate::ids::GOBLIN_FIREBUG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Firebug: When this creature leaves the battlefield, sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FIREBUG,
        "Goblin Firebug",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            sacrifices(
                PlayerRef::Controller,
                ObjectFilter::permanent().with_type(CardType::Land),
                1,
            ),
        )
        .with_text("When this creature leaves the battlefield, sacrifice a land."),
    )
}
