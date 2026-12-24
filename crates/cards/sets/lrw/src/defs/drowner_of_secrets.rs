use crate::ids::DROWNER_OF_SECRETS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drowner of Secrets: Tap an untapped Merfolk you control: Target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNER_OF_SECRETS,
        "Drowner of Secrets",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            // Rule 109.2: any Merfolk permanent, a noncreature one included.
            vec![Cost::tap_matching(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
                1,
            )],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Tap an untapped Merfolk you control: Target player mills a card."),
    )
}
