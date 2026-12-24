use crate::helpers::*;
use crate::ids::PARK_HEIGHTS_MAVERICK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Park Heights Maverick: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// This creature can't be blocked by creatures with power 2 or less.
// Whenever this creature deals combat damage to a player or dies, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARK_HEIGHTS_MAVERICK,
        "Park Heights Maverick",
        "{2}{G}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::dethrone())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_deals_combat_damage_to_player(),
                Trigger::this_dies(),
            ]),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever this creature deals combat damage to a player or dies, proliferate."),
    )
}
