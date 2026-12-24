use crate::ids::WELL_WORN_SPATULA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Well-Worn Spatula: When this Equipment enters, you gain 2 life.
// Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WELL_WORN_SPATULA, "Well-Worn Spatula", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::when_enters(Effect::gain_life(2))
                .with_text("When this Equipment enters, you gain 2 life."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::equip("{1}"))
}
