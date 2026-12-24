use crate::helpers::*;
use crate::ids::TELLAH_GREAT_SAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Tellah, Great Sage: Whenever you cast a noncreature spell, create a 1/1 colorless Hero creature token. If four or more mana was spent to cast that spell, draw two cards. If eight or more mana was spent to cast that spell, sacrifice Tellah and it deals that much damage to each opponent.
pub fn card() -> CardDefinition {
    let spent = || mana_spent_on(Objects::Triggering);
    CardDefinition::creature(
        TELLAH_GREAT_SAGE,
        "Tellah, Great Sage",
        "{3}{U}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fin", token_ids::HERO_1_1_COLORLESS), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: spent(),
                        n: 4,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                ),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: spent(),
                        n: 8,
                    },
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            amount: spent(),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 colorless Hero creature token. If four or more mana was spent to cast that spell, draw two cards. If eight or more mana was spent to cast that spell, sacrifice Tellah and it deals that much damage to each opponent."),
    )
}
