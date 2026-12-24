use crate::helpers::*;
use crate::ids::ANIMAL_ATTENDANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Animal Attendant: {T}: Add one mana of any color. If that mana is spent to cast a non-Human creature spell, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANIMAL_ATTENDANT,
        "Animal Attendant",
        "{1}{G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(tap_mana_ability(
        // Rules 106.6 / 400.7a / 614.1c: the spell gains "this enters with an
        // additional +1/+1 counter", which its permanent has.
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
            restriction: None,
            rider: Some(ManaRider::SpellGainsAbility {
                spells: ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .not_subtype("Human"),
                ability: Box::new(Ability::Static(StaticAbility::EntersWithCounters {
                    filter: ObjectFilter::attached_self(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                    condition: None,
                })),
            }),
            persistent: false,
        },
    ))
}
