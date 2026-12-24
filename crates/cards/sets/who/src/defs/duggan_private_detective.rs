use crate::helpers::*;
use crate::ids::DUGGAN_PRIVATE_DETECTIVE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Duggan, Private Detective: Duggan's power and toughness are each equal to the number of cards in your hand.
// Whenever Duggan enters or attacks, investigate.
// The Most Important Punch in History — {1}{G}, {T}: Duggan deals damage equal to twice its power to another target creature. Activate only once.
pub fn card() -> CardDefinition {
    let cards = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        DUGGAN_PRIVATE_DETECTIVE,
        "Duggan, Private Detective",
        "{2}{G}{U}",
        &["Human", "Detective"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: cards(),
            toughness: cards(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever Duggan enters or attacks, investigate."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            ..ActivatedAbility::new(
                vec![mana("{1}{G}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        2,
                    ),
                },
            )
        })
        .with_text("The Most Important Punch in History — {1}{G}, {T}: Duggan deals damage equal to twice its power to another target creature. Activate only once."),
    )
}
