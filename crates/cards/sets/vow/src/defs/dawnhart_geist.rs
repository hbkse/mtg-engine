use crate::ids::DAWNHART_GEIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dawnhart Geist: Whenever you cast an enchantment spell, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNHART_GEIST,
        "Dawnhart Geist",
        "{1}{W}",
        &["Spirit", "Warlock"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
            ),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you cast an enchantment spell, you gain 2 life."),
    )
}
