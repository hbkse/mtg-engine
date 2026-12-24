use crate::ids::UNSETTLING_TWINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unsettling Twins: When this creature enters, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSETTLING_TWINS,
        "Unsettling Twins",
        "{3}{W}",
        &["Human"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::manifest_dread())
            .with_text("When this creature enters, manifest dread."),
    )
}
