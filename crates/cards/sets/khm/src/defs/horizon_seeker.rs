use crate::helpers::*;
use crate::ids::HORIZON_SEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Horizon Seeker: Boast — {1}{G}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORIZON_SEEKER,
        "Horizon Seeker",
        "{2}{G}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}{G}")],
            vec![],
            search_basic_lands(1, CardDestination::Hand),
        )
        .with_text("Boast — {1}{G}: Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
