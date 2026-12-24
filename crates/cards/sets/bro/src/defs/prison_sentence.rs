use crate::ids::PRISON_SENTENCE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Prison Sentence: Enchant creature
// When this Aura enters, scry 2.
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRISON_SENTENCE,
        "Prison Sentence",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this Aura enters, scry 2."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    // Mana abilities included (rule 602.5).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
