use crate::helpers::*;
use crate::ids::MERFOLK_WINDROBBER;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, DamageRecipient, Keyword, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Merfolk Windrobber: Flying
// Whenever this creature deals combat damage to a player, that player mills a card.
// Sacrifice this creature: Draw a card. Activate only if an opponent has eight or more cards in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_WINDROBBER,
        "Merfolk Windrobber",
        "{U}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player mills a card."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(opponent_has_eight_in_graveyard()),
            ..ActivatedAbility::new(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
        })
        .with_text("Sacrifice this creature: Draw a card. Activate only if an opponent has eight or more cards in their graveyard."),
    )
}
