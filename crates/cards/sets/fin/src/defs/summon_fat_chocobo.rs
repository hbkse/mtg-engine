use crate::helpers::*;
use crate::ids::SUMMON_FAT_CHOCOBO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Summon: Fat Chocobo: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Wark — Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
// II, III, IV — Kerplunk — Creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_FAT_CHOCOBO, "Summon: Fat Chocobo", "{4}{G}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Bird"])
        .with_pt(4, 4)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("fin", token_ids::BIRD_2_2_GREEN), 1),
            )
            .with_text("I — Wark — Create a 2/2 green Bird creature token with \"Whenever a land you control enters, this token gets +1/+0 until end of turn.\""),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3, 4],
                vec![],
                // Rule 611.2c: the creatures as the chapter resolves.
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            )
            .with_text("II, III, IV — Kerplunk — Creatures you control gain trample until end of turn."),
        )
}
