use crate::helpers::*;
use crate::ids::STARFIELD_MYSTIC;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Starfield Mystic: Enchantment spells you cast cost {1} less to cast.
// Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFIELD_MYSTIC,
        "Starfield Mystic",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(Enchantment),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: judged as the enchantment last existed.
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().with_type(Enchantment).you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, put a +1/+1 counter on this creature."),
    )
}
