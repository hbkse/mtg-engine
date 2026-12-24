use crate::ids::SEASONED_HALLOWBLADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Seasoned Hallowblade: Discard a card: Tap this creature. It gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEASONED_HALLOWBLADE,
        "Seasoned Hallowblade",
        "{1}{W}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]),
        )
        .with_text("Discard a card: Tap this creature. It gains indestructible until end of turn."),
    )
}
