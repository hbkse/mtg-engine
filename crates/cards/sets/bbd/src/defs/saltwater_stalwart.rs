use crate::ids::SALTWATER_STALWART;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saltwater Stalwart: Whenever this creature deals damage to an opponent, target player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALTWATER_STALWART,
        "Saltwater Stalwart",
        "{3}{U}",
        &["Merfolk", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever this creature deals damage to an opponent, target player draws a card.",
        ),
    )
}
