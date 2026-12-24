use crate::helpers::*;
use crate::ids::CABAL_EXECUTIONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cabal Executioner: Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.
// Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_EXECUTIONER,
        "Cabal Executioner",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            sacrifices(PlayerRef::Triggering, ObjectFilter::creature(), 1),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice."),
    )
    .with_ability(Ability::morph("{3}{B}{B}"))
}
