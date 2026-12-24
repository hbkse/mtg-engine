use crate::helpers::*;
use crate::ids::NIGHT_CLUBBER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Night Clubber: When this creature enters, creatures your opponents control get -1/-1 until end of turn.
// Blitz {2}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_CLUBBER,
        "Night Clubber",
        "{1}{B}{B}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        })
        .with_text(
            "When this creature enters, creatures your opponents control get -1/-1 until end of turn.",
        ),
    )
    .blitz("{2}{B}")
}
