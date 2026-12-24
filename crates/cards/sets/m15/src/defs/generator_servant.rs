use crate::helpers::*;
use crate::ids::GENERATOR_SERVANT;
use mtg_engine_core::ability::{Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRider, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Generator Servant: {T}, Sacrifice this creature: Add {C}{C}. If any of that mana is spent on a creature spell, it gains haste until end of turn. (That creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERATOR_SERVANT,
        "Generator Servant",
        "{1}{R}",
        &["Elemental"],
        2,
        1,
    )
    // Rule 106.6: the rider applies to the spell the mana is spent on.
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Colorless, Colorless]),
            restriction: None,
            rider: Some(ManaRider::SpellGainsKeyword {
                spells: ObjectFilter::spell().with_type(CardType::Creature),
                keyword: Haste,
                lasts: false,
            }),
            persistent: false,
        },
    ))
}
