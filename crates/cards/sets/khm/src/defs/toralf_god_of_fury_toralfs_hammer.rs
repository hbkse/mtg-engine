use crate::helpers::*;
use crate::ids::TORALF_GOD_OF_FURY_TORALFS_HAMMER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Toralf, God of Fury: Trample
// Whenever a creature or planeswalker an opponent controls is dealt excess noncombat damage, Toralf deals damage equal to the excess to any target other than that permanent.
// // Toralf's Hammer: Equipped creature has "{1}{R}, {T}, Unattach Toralf's Hammer: It deals 3 damage to any target. Return Toralf's Hammer to its owner's hand."
// Equipped creature gets +3/+0 as long as it's legendary.
// Equip {1}{R}
pub fn card() -> CardDefinition {
    let hammer = || ObjectFilter::permanent().granting_source();
    CardDefinition::creature(
        TORALF_GOD_OF_FURY_TORALFS_HAMMER,
        "Toralf, God of Fury",
        "{2}{R}{R}",
        &["God"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        // Rules 120.10 / 603.2: the excess of that damage event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Creature, CardType::Planeswalker])
                            .opponent_controls(),
                    )
                    .with(EventPredicate::Combat(false))
                    .with(EventPredicate::Excess),
            ),
            vec![TargetSpec::any_other_target(
                ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventExcessDamage,
            },
        )
        .with_text("Whenever a creature or planeswalker an opponent controls is dealt excess noncombat damage, Toralf deals damage equal to the excess to any target other than that permanent."),
    )
    .with_modal_back_face(
        CardDefinition::equipment(
            TORALF_GOD_OF_FURY_TORALFS_HAMMER,
            "Toralf's Hammer",
            "{1}{R}",
            "{1}{R}",
        )
        .legendary()
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            // Rules 201.5a / 701.3d: the Hammer that granted it is
            // unattached as a cost, deals the damage, and is returned.
            ability: Box::new(
                Ability::activated(
                    vec![
                        mana("{1}{R}"),
                        Cost::Tap,
                        Cost::Unattach(hammer()),
                    ],
                    vec![TargetSpec::any_target()],
                    Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::Matching(hammer()),
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(3),
                        },
                        Effect::ReturnToHand(Objects::Matching(hammer())),
                    ]),
                )
                .with_text("{1}{R}, {T}, Unattach Toralf's Hammer: It deals 3 damage to any target. Return Toralf's Hammer to its owner's hand."),
            ),
        }))
        .with_ability(Ability::anthem(
            ObjectFilter::attached().supertype(Supertype::Legendary),
            3,
            0,
        )),
    )
}
