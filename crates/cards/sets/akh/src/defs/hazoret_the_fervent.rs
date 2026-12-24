use crate::helpers::*;
use crate::ids::HAZORET_THE_FERVENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hazoret the Fervent: Indestructible, haste
// Hazoret can't attack or block unless you have one or fewer cards in hand.
// {2}{R}, Discard a card: Hazoret deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZORET_THE_FERVENT,
        "Hazoret the Fervent",
        "{3}{R}",
        &["God"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Indestructible, Keyword::Haste])
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_own()),
            n: 2,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::DiscardCard],
            vec![],
            damage_each_opponent(2),
        )
        .with_text("{2}{R}, Discard a card: Hazoret deals 2 damage to each opponent."),
    )
}
