use crate::helpers::*;
use crate::ids::SYLVAN_OFFERING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sylvan Offering: Choose an opponent. You and that player each create an X/X green Treefolk creature token.
// Choose an opponent. You and that player each create X 1/1 green Elf Warrior creature tokens.
pub fn card() -> CardDefinition {
    // Two players: each "choose an opponent" has one to choose.
    let each_player = |effect| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(effect),
    };
    CardDefinition::sorcery(SYLVAN_OFFERING, "Sylvan Offering", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            each_player(Effect::sized_tokens_for(
                PlayerRef::ThatPlayer,
                token("c14", token_ids::TREEFOLK_X_X_GREEN),
                Amount::Fixed(1),
                Amount::X,
            )),
            each_player(Effect::create_tokens_for(
                PlayerRef::ThatPlayer,
                token("c14", token_ids::ELF_WARRIOR_1_1_GREEN),
                Amount::X,
            )),
        ]),
    )
}
