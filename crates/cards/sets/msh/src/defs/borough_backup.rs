use crate::helpers::*;
use crate::ids::BOROUGH_BACKUP;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Borough Backup: Create two 3/2 white Hero creature tokens with vigilance.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOROUGH_BACKUP, "Borough Backup", "{4}{W}")
        .spell(
            vec![],
            Effect::create_tokens(token("msh", token_ids::HERO_3_2_WHITE), 2),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
