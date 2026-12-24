use crate::ids::SQUEE_THE_IMMORTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::FilterZone;

// Squee, the Immortal: You may cast this card from your graveyard or from exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUEE_THE_IMMORTAL,
        "Squee, the Immortal",
        "{1}{R}{R}",
        &["Goblin"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
    .with_ability(Ability::may_cast_this_from(FilterZone::Exile))
}
