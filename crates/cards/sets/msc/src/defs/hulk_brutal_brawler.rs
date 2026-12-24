use crate::helpers::*;
use crate::ids::HULK_BRUTAL_BRAWLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Hulk, Brutal Brawler: Hulk attacks each combat if able.
// Whenever Hulk attacks, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULK_BRUTAL_BRAWLER,
        "Hulk, Brutal Brawler",
        "{2}{G}{G}",
        &["Gamma", "Berserker", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            plus_counter(Objects::Matching(creatures_you_control().other())),
        )
        .with_text(
            "Whenever Hulk attacks, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
