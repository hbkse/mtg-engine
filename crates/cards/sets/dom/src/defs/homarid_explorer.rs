use crate::ids::HOMARID_EXPLORER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Homarid Explorer: When this creature enters, target player mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOMARID_EXPLORER,
        "Homarid Explorer",
        "{3}{U}",
        &["Homarid", "Scout"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("When this creature enters, target player mills four cards."),
    )
}
