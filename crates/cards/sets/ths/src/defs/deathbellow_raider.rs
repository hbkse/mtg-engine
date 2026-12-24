use crate::helpers::*;
use crate::ids::DEATHBELLOW_RAIDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deathbellow Raider: This creature attacks each combat if able.
// {2}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBELLOW_RAIDER,
        "Deathbellow Raider",
        "{1}{R}",
        &["Minotaur", "Berserker"],
        2,
        3,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{B}: Regenerate this creature."),
    )
}
