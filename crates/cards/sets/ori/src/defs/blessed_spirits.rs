use crate::ids::BLESSED_SPIRITS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Blessed Spirits: Flying
// Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLESSED_SPIRITS,
        "Blessed Spirits",
        "{2}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast an enchantment spell, put a +1/+1 counter on this creature."),
    )
}
