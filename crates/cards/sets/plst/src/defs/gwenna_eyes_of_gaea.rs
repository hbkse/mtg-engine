use crate::helpers::*;
use crate::ids::GWENNA_EYES_OF_GAEA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gwenna, Eyes of Gaea: {T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells or activate abilities of creature sources.
// Whenever you cast a creature spell with power 5 or greater, put a +1/+1 counter on Gwenna and untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWENNA_EYES_OF_GAEA,
        "Gwenna, Eyes of Gaea",
        "{2}{G}",
        &["Elf", "Druid", "Scout"],
        2,
        3,
    )
    .legendary()
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::any_combination(Amount::Fixed(2)),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
            abilities_of: Some(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .min_power(5),
            ),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::Untap(Objects::This),
            ]),
        )
        .with_text("Whenever you cast a creature spell with power 5 or greater, put a +1/+1 counter on Gwenna and untap it."),
    )
}
