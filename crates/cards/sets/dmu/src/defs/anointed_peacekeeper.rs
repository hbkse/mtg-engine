use crate::ids::ANOINTED_PEACEKEEPER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anointed Peacekeeper: Vigilance
// As this creature enters, look at an opponent's hand, then choose any card name.
// Spells your opponents cast with the chosen name cost {2} more to cast.
// Activated abilities of sources with the chosen name cost {2} more to activate unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTED_PEACEKEEPER,
        "Anointed Peacekeeper",
        "{2}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::AsEntersChoose {
        kind: EnterChoiceKind::CardName,
        look_at_opponents_hand: true,
        among: vec![],
        among_opponents_hands: false,
        by_opponent: false,
        abilities: vec![],
    }))
    // Rule 601.2f.
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().opponent_controls().chosen_name(),
        amount: 2,
    }))
    // Rules 602.2b / 605.1a.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(
            ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
            "{2}",
        )
        .unless_mana_abilities(),
    ))
}
