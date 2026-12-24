use crate::helpers::*;
use crate::ids::THE_SCARLET_WITCH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};

// The Scarlet Witch: Instant and sorcery spells you cast with mana value 4 or greater cost {X} less to cast, where X is The Scarlet Witch's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SCARLET_WITCH,
        "The Scarlet Witch",
        "{2}{R}",
        &["Mutant", "Warlock", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: instant_or_sorcery_spell().min_mana_value(4),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
    }))
}
