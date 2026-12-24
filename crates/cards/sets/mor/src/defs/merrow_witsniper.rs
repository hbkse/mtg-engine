use crate::ids::MERROW_WITSNIPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Merrow Witsniper: When this creature enters, target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_WITSNIPER,
        "Merrow Witsniper",
        "{U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, target player mills a card."),
    )
}
