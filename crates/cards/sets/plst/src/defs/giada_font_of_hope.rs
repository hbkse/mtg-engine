use crate::helpers::*;
use crate::ids::GIADA_FONT_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Giada, Font of Hope: Flying, vigilance. Each other Angel you control enters with an additional +1/+1 counter on it for each Angel you already control. {T}: Add {W}. Spend this mana only to cast an Angel spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIADA_FONT_OF_HOPE,
        "Giada, Font of Hope",
        "{1}{W}",
        &["Angel"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::permanent()
            .you_control()
            .subtype("Angel")
            .other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            // Rule 614.12: "already", so not the Angel entering.
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Angel")
                    .other_than(Objects::Affected),
            ),
            what: Aggregate::Count,
        },
        condition: None,
    }))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![White]),
        restriction: Some(ManaRestriction {
            other_costs: false,
            equip_abilities: false,
            spells: Some(ObjectFilter::spell().subtype("Angel")),
            abilities_of: None,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
