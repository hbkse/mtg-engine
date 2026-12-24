use crate::ids::KROSAN_DROVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Krosan Drover: Creature spells you cast with mana value 6 or greater cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KROSAN_DROVER, "Krosan Drover", "{3}{G}", &["Elf"], 2, 2).with_ability(
        Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .min_mana_value(6),
            amount: 2,
            per: None,
        }),
    )
}
