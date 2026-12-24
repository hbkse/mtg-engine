use crate::ids::ZOYOWA_LAVA_TONGUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Zoyowa Lava-Tongue: Deathtouch
// At the beginning of your end step, if you descended this turn, each opponent may discard a card or sacrifice a permanent of their choice. Zoyowa deals 3 damage to each opponent who didn't. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOYOWA_LAVA_TONGUE,
        "Zoyowa Lava-Tongue",
        "{B}{R}",
        &["Goblin", "Warlock"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    // A permanent the paying opponent controls.
                    cost: ResolutionCost::SacrificeOrDiscard {
                        sacrifice: ObjectFilter::permanent(),
                        discard: ObjectFilter::card_in_hand(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::Fixed(3),
                    })),
                }),
            },
        )
        .with_text("At the beginning of your end step, if you descended this turn, each opponent may discard a card or sacrifice a permanent of their choice. Zoyowa deals 3 damage to each opponent who didn't."),
    )
}
