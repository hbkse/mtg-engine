use crate::ids::BASHFUL_BEASTIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bashful Beastie: When this creature dies, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASHFUL_BEASTIE,
        "Bashful Beastie",
        "{4}{G}",
        &["Beast"],
        5,
        4,
    )
    .with_ability(
        Ability::when_dies(Effect::manifest_dread())
            .with_text("When this creature dies, manifest dread."),
    )
}
