use crate::ids::HAND_TO_HAND;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hand to Hand: During combat, players can't cast instant spells or activate abilities that aren't mana abilities.
pub fn card() -> CardDefinition {
    let during_combat = || Condition::DuringCombat {
        before_blockers: false,
    };
    CardDefinition::enchantment(HAND_TO_HAND, "Hand to Hand", "{2}{R}")
        .with_ability(Ability::as_long_as(
            during_combat(),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell().with_type(CardType::Instant),
                casters: Who::Any,
            },
        ))
        .with_ability(Ability::as_long_as(
            during_combat(),
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
                .except_mana_abilities(),
        ))
}
