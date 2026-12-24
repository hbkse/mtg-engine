use crate::helpers::creature_or_planeswalker;
use crate::ids::LONG_GOODBYE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Long Goodbye: This spell can't be countered. (This includes by the ward ability.)
// Destroy target creature or planeswalker with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LONG_GOODBYE, "Long Goodbye", "{1}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                creature_or_planeswalker().max_mana_value(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
