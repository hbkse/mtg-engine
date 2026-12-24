use crate::helpers::*;
use crate::ids::OAKHAME_ADVERSARY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Oakhame Adversary: This spell costs {2} less to cast if an opponent controls a green permanent.
// Deathtouch
// Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKHAME_ADVERSARY,
        "Oakhame Adversary",
        "{3}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(one_exists(
                ObjectFilter::permanent()
                    .color(Color::Green)
                    .controlled_by_that_player(),
            )),
        }),
    })
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
