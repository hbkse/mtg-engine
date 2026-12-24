use crate::ids::REEF_PIRATES;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reef Pirates: Whenever this creature deals damage to an opponent, that player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REEF_PIRATES,
        "Reef Pirates",
        "{1}{U}{U}",
        &["Zombie", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, that player mills a card."),
    )
}
