use crate::helpers::*;
use crate::ids::LUPINE_PROTOTYPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lupine Prototype: This creature can't attack or block unless a player has no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUPINE_PROTOTYPE,
        "Lupine Prototype",
        "{2}",
        &["Wolf", "Construct"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        // Restricted unless some player has an empty hand.
        Condition::Not(Box::new(Condition::ForAnyPlayer {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                n: 1,
            }))),
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
