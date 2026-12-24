use crate::helpers::*;
use crate::ids::SHOCKER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shocker: Whenever this creature deals damage to a player, that player discards all the cards in their hand, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHOCKER, "Shocker", "{1}{R}", &["Insect"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: None,
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::named("discarded"),
                },
            ]),
        )
        .with_text("Whenever this creature deals damage to a player, that player discards all the cards in their hand, then draws that many cards."),
    )
}
