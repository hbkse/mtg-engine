use crate::helpers::*;
use crate::ids::BANSHEE_OF_THE_DREAD_CHOIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Banshee of the Dread Choir: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Whenever this creature deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANSHEE_OF_THE_DREAD_CHOIR,
        "Banshee of the Dread Choir",
        "{3}{B}{B}",
        &["Spirit"],
        4,
        4,
    )
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    )
}
