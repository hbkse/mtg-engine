use crate::helpers::*;
use crate::ids::RISE_FROM_THE_NETHER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Rise from the Nether: Create a 3/1 black Mindless-One creature token for each noncreature, nonland card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISE_FROM_THE_NETHER, "Rise from the Nether", "{6}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mdd", token_ids::MINDLESS_ONE),
                count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land),
                ),
            ),
        )
}
