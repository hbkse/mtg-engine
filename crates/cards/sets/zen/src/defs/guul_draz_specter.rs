use crate::helpers::*;
use crate::ids::GUUL_DRAZ_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Guul Draz Specter: Flying
// This creature gets +3/+3 as long as an opponent has no cards in hand.
// Whenever this creature deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUUL_DRAZ_SPECTER,
        "Guul Draz Specter",
        "{2}{B}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountEquals {
                amount: count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                n: 0,
            }),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    )
}
