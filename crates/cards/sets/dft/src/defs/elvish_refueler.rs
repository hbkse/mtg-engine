use crate::helpers::*;
use crate::ids::ELVISH_REFUELER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Elvish Refueler: During your turn, as long as you haven't activated an exhaust ability this turn, you may activate exhaust abilities as though they haven't been activated.
// Exhaust — {1}{G}: Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_REFUELER,
        "Elvish Refueler",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        3,
    )
    // Rules 702.177a-b.
    .with_ability(Ability::Static(
        StaticAbility::exhaust_as_though_not_activated(),
    ))
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{1}{G}"))],
            vec![],
            plus_one_counter_on(Objects::This),
            false,
        )
        .with_text("Exhaust — {1}{G}: Put a +1/+1 counter on this creature."),
    )
}
