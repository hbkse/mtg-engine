use crate::helpers::*;
use crate::ids::ENEMY_OF_ENLIGHTENMENT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Enemy of Enlightenment: Flying
// This creature gets -1/-1 for each card in your opponents' hands.
// At the beginning of your upkeep, each player discards a card.
pub fn card() -> CardDefinition {
    let cards = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
            )),
            -1,
        )
    };
    CardDefinition::creature(
        ENEMY_OF_ENLIGHTENMENT,
        "Enemy of Enlightenment",
        "{5}{B}",
        &["Demon"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: cards(),
        toughness: cards(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("At the beginning of your upkeep, each player discards a card."),
    )
}
