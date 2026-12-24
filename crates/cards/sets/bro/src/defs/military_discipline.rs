use crate::ids::MILITARY_DISCIPLINE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Flash},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Military Discipline: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains first strike until end of turn.
// Enchanted creature gets +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MILITARY_DISCIPLINE,
        "Military Discipline",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::gain_keyword(Objects::Attached, FirstStrike),
        )
        .with_text(
            "When this Aura enters, enchanted creature gains first strike until end of turn.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
