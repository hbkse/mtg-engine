use crate::ids::SUQATA_FIREWALKER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Suq'Ata Firewalker: This creature can't be the target of red spells or abilities from red sources.
// {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUQATA_FIREWALKER,
        "Suq'Ata Firewalker",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().color(Color::Red)),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
