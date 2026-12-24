use crate::helpers::*;
use crate::ids::THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Emperor of Palamecia: {T}: Add {U} or {R}. Spend this mana only to cast a noncreature spell.
// Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on The Emperor of Palamecia. Then if it has three or more +1/+1 counters on it, transform it.
// // The Lord Master of Hell: Starfall — Whenever The Lord Master of Hell attacks, it deals X damage to each opponent, where X is the number of noncreature, nonland cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL,
        "The Emperor of Palamecia",
        "{U}{R}",
        &["Human", "Noble", "Wizard"],
        2,
        2,
    )
    .legendary()
    // Rule 106.6: the mana is restricted to noncreature spells.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: vec![Blue, Red],
            count: 1,
        },
        restriction: Some(ManaRestriction {
            spells: Some(noncreature_spell()),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, noncreature_spell()),
            Condition::AmountAtLeast {
                amount: mana_spent_on(Objects::Triggering),
                n: 4,
            },
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        },
                        n: 3,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1 counter on The Emperor of Palamecia. Then if it has three or more +1/+1 counters on it, transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_EMPEROR_OF_PALAMECIA_THE_LORD_MASTER_OF_HELL,
            "The Lord Master of Hell",
            "",
            &["Demon", "Noble", "Wizard"],
            3,
            3,
        )
        .legendary()
        .with_color_indicator(&[mtg_engine_core::mana::Color::Blue, mtg_engine_core::mana::Color::Red])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    ),
                },
            )
            .with_text("Starfall — Whenever The Lord Master of Hell attacks, it deals X damage to each opponent, where X is the number of noncreature, nonland cards in your graveyard."),
        ),
    )
}
