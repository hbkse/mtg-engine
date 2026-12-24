use crate::helpers::*;
use crate::ids::ARM_MOUNTED_ANCHOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Arm-Mounted Anchor: Equipped creature gets +2/+2 and has menace.
// Whenever equipped creature deals combat damage to a player, draw two cards. Then discard two cards unless you discard a Pirate card.
// Equip {2}. This ability costs {2} less to activate if you have one or fewer cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARM_MOUNTED_ANCHOR, "Arm-Mounted Anchor", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    // Rule 701.9a: a Pirate card put from hand into the
                    // graveyard this way is discarded.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().subtype("Pirate"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }
                    .named("discarded"),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("discarded"),
                            n: 0,
                        },
                        discard(2),
                    ),
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, draw two cards. Then discard two cards unless you discard a Pirate card."),
        )
        .with_ability(Ability::EquipCostsLess {
            cost: cost("{2}"),
            less: Amount::IfElse {
                condition: Box::new(Condition::Not(Box::new(cards_in_hand_at_least(2)))),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
}
