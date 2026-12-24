use crate::helpers::*;
use crate::ids::PRIMAL_PRAYERS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Primal Prayers: When this enchantment enters, you get {E}{E} (two energy counters).
// You may cast creature spells with mana value 3 or less by paying {E} rather than paying their mana costs. If you cast a spell this way, you may cast it as though it had flash.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMAL_PRAYERS, "Primal Prayers", "{2}{G}{G}")
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this enchantment enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .max_mana_value(3),
            cost: cost("{0}"),
            once_each_turn: false,
            casters: Who::You,
            x_is: None,
            other: vec![Cost::PayEnergy(1)],
            as_though_flash: true,
        }))
}
