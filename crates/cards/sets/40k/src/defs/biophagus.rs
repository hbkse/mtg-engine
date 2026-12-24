use crate::helpers::*;
use crate::ids::BIOPHAGUS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Biophagus: Genomic Enhancement — {T}: Add one mana of any color. If this mana is spent to cast a creature spell, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOPHAGUS,
        "Biophagus",
        "{1}{G}",
        &["Human", "Tyranid", "Wizard"],
        1,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        // Rules 106.6 / 400.7a / 614.1c: the spell gains "this enters with an
        // additional +1/+1 counter", which its permanent has.
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: None,
            rider: Some(ManaRider::SpellGainsAbility {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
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
