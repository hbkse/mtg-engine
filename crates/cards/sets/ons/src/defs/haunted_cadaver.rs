use crate::helpers::*;
use crate::ids::HAUNTED_CADAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Haunted Cadaver: Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards three cards.
// Morph {1}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTED_CADAVER,
        "Haunted Cadaver",
        "{3}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_sacrifice_it(discard_for(3, PlayerRef::Triggering)),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards three cards."),
    )
    .with_ability(Ability::morph("{1}{B}"))
}
