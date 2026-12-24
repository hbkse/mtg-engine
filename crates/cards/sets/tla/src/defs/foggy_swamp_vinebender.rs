use crate::helpers::*;
use crate::ids::FOGGY_SWAMP_VINEBENDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Foggy Swamp Vinebender: This creature can't be blocked by creatures with power 2 or less.
// Waterbend {5}: Put a +1/+1 counter on this creature. Activate only during your turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOGGY_SWAMP_VINEBENDER,
        "Foggy Swamp Vinebender",
        "{3}{G}",
        &["Human", "Plant", "Ally"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::waterbend("{5}")],
                vec![],
                plus_one_counter(Objects::This),
            )
        })
        .with_text(
            "Waterbend {5}: Put a +1/+1 counter on this creature. Activate only during your turn.",
        ),
    )
}
