use crate::helpers::*;
use crate::ids::KRANG_MASTER_MIND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Krang, Master Mind: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// When Krang enters, if you have fewer than four cards in hand, draw cards equal to the difference.
// Krang gets +1/+0 for each other artifact you control.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    let cards_in_hand = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        KRANG_MASTER_MIND,
        "Krang, Master Mind",
        "{6}{U}{U}",
        &["Utrom", "Warrior"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::Affinity(artifacts()))
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: cards_in_hand(),
                n: 4,
            })),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Minus(Box::new(Amount::Fixed(4)), Box::new(cards_in_hand())),
            },
        )
        .with_text("When Krang enters, if you have fewer than four cards in hand, draw cards equal to the difference."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(artifacts().other()),
        toughness: Amount::Fixed(0),
    }))
}
