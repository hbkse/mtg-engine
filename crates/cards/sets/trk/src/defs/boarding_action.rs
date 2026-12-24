use crate::helpers::*;
use crate::ids::BOARDING_ACTION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Boarding Action: Create a 2/1 red Klingon Warrior creature token with haste.
// Beam me up {2}{R} (You may cast this card from your graveyard for {2}{R} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOARDING_ACTION, "Boarding Action", "{1}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("trk", token_ids::KLINGON_WARRIOR), 1),
        )
        .with_ability(Ability::beam_me_up("{2}{R}"))
}
