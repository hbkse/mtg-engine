use crate::helpers::*;
use crate::ids::NICOL_BOLAS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Nicol Bolas: Flying
// At the beginning of your upkeep, sacrifice Nicol Bolas unless you pay {U}{B}{R}.
// Whenever Nicol Bolas deals damage to an opponent, that player discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NICOL_BOLAS,
        "Nicol Bolas",
        "{2}{U}{U}{B}{B}{R}{R}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}{B}{R}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your upkeep, sacrifice Nicol Bolas unless you pay {U}{B}{R}.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Discard {
                player: PlayerRef::Triggering,
                count: None,
            },
        )
        .with_text(
            "Whenever Nicol Bolas deals damage to an opponent, that player discards their hand.",
        ),
    )
}
