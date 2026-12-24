use crate::ids::RAGEMONGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ragemonger: Minotaur spells you cast cost {B}{R} less to cast. This effect reduces only the amount of colored mana you pay. (For example, if you cast a Minotaur spell with mana cost {2}{R}, it costs {2} to cast.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGEMONGER,
        "Ragemonger",
        "{1}{B}{R}",
        &["Minotaur", "Shaman"],
        2,
        3,
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(ObjectFilter::spell().subtype("Minotaur"), "{B}{R}")
            .reducing_only_colored_mana(),
    ))
}
