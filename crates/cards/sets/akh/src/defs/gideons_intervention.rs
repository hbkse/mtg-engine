use crate::ids::GIDEONS_INTERVENTION;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gideon's Intervention: As this enchantment enters, choose a card name.
// Your opponents can't cast spells with the chosen name.
// Prevent all damage that would be dealt to you and permanents you control by sources with the chosen name.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GIDEONS_INTERVENTION, "Gideon's Intervention", "{2}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().chosen_name(),
            casters: Who::Opponent,
        }))
        // Rule 615.1a: damage to you and to permanents you control.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::permanent().you_control()),
            to_player: Some(Who::You),
            from: Some(ObjectFilter::in_zone(FilterZone::Any).chosen_name()),
            amount: PreventionAmount::All,
            then: None,
        }))
}
