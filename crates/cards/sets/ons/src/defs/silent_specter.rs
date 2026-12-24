use crate::helpers::*;
use crate::ids::SILENT_SPECTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Silent Specter: Flying
// Whenever this creature deals combat damage to a player, that player discards two cards.
// Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_SPECTER,
        "Silent Specter",
        "{4}{B}{B}",
        &["Specter"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(2, PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards two cards."),
    )
    .with_ability(Ability::morph("{3}{B}{B}"))
}
