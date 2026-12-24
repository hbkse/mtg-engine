use crate::ids::THRESHER_BEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Thresher Beast: Whenever this creature becomes blocked, defending player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRESHER_BEAST, "Thresher Beast", "{3}{G}{G}", &["Beast"], 4, 4).with_ability(
        Ability::triggered(
            // Rule 509.3c.
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::DefendingPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature becomes blocked, defending player sacrifices a land of their choice."),
    )
}
