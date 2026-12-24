use crate::helpers::*;
use crate::ids::MIST_SYNDICATE_NAGA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mist-Syndicate Naga: Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIST_SYNDICATE_NAGA, "Mist-Syndicate Naga", "{2}{U}", &["Snake", "Ninja"], 3, 1)
        .with_ability(Ability::ninjutsu("{2}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                token_copy(Objects::This, CopyExceptions::default()),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a token that's a copy of this creature."),
        )
}
