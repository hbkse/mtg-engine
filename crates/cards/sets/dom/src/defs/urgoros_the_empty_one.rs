use crate::ids::URGOROS_THE_EMPTY_ONE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Urgoros, the Empty One: Flying
// Whenever Urgoros deals combat damage to a player, that player discards a card at random. If the player can't, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URGOROS_THE_EMPTY_ONE,
        "Urgoros, the Empty One",
        "{4}{B}{B}",
        &["Specter"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::DiscardAtRandom {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                }.named("discarded"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("discarded"),
                        n: 0,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever Urgoros deals combat damage to a player, that player discards a card at random. If the player can't, you draw a card."),
    )
}
