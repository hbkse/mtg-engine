use crate::helpers::token;
use crate::ids::GYSAHL_GREENS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gysahl Greens: Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
// Flashback {6}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GYSAHL_GREENS, "Gysahl Greens", "{1}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("fin", token_ids::BIRD_2_2_GREEN), 1),
        )
        .with_ability(Ability::flashback("{6}{G}"))
}
