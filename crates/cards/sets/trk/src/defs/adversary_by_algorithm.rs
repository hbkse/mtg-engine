use crate::helpers::*;
use crate::ids::ADVERSARY_BY_ALGORITHM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Adversary by Algorithm: Create a 3/3 colorless Illusion artifact creature token.
// Beam me up {3}{G} (You may cast this card from your graveyard for {3}{G} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ADVERSARY_BY_ALGORITHM, "Adversary by Algorithm", "{2}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("trk", token_ids::ILLUSION_3_3_COLORLESS), 1),
        )
        .with_ability(Ability::beam_me_up("{3}{G}"))
}
