use crate::helpers::*;
use crate::ids::GILT_LEAF_AMBUSH;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Gilt-Leaf Ambush: Create two 1/1 green Elf Warrior creature tokens. Clash
// with an opponent. If you win, those creatures gain deathtouch until end of
// turn.
// The clash moves nothing "those creatures" refers to (rule 701.30).
pub fn card() -> CardDefinition {
    CardDefinition::instant(GILT_LEAF_AMBUSH, "Gilt-Leaf Ambush", "{2}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("lrw", token_ids::ELF_WARRIOR_1_1_GREEN), 2)
                    .named("created"),
                Effect::clash(),
                Effect::when(
                    Condition::won_clash(),
                    Effect::gain_keyword(Objects::named("created"), Keyword::Deathtouch),
                ),
            ]),
        )
}
