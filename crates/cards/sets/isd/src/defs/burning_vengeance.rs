use crate::ids::BURNING_VENGEANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Burning Vengeance: Whenever you cast a spell from your graveyard, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BURNING_VENGEANCE, "Burning Vengeance", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().cast_from(FilterZone::Graveyard).you_own()),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever you cast a spell from your graveyard, this enchantment deals 2 damage to any target."),
    )
}
