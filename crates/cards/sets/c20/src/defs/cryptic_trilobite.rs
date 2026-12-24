use crate::helpers::*;
use crate::ids::CRYPTIC_TRILOBITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Cryptic Trilobite: This creature enters with X +1/+1 counters on it.
// Remove a +1/+1 counter from this creature: Add {C}{C}. Spend this mana only to activate abilities.
// {1}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYPTIC_TRILOBITE,
        "Cryptic Trilobite",
        "{X}{X}",
        &["Trilobite"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(mana_ability(
        vec![Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 1,
        }],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]),
            restriction: Some(ManaRestriction {
                equip_abilities: false,
                spells: None,
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
                other_costs: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{1}, {T}: Put a +1/+1 counter on this creature."),
    )
}
