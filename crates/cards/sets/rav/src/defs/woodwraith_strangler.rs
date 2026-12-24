use crate::helpers::*;
use crate::ids::WOODWRAITH_STRANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Woodwraith Strangler: Exile a creature card from your graveyard: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODWRAITH_STRANGLER,
        "Woodwraith Strangler",
        "{2}{B}{G}",
        &["Plant", "Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::ExileMatching(creature_card_in_your_graveyard())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Exile a creature card from your graveyard: Regenerate this creature."),
    )
}
