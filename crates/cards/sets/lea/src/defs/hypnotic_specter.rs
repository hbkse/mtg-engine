use crate::ids::HYPNOTIC_SPECTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hypnotic Specter: Flying
// Whenever this creature deals damage to an opponent, that player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPNOTIC_SPECTER,
        "Hypnotic Specter",
        "{1}{B}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, that player discards a card at random."),
    )
}
