use crate::helpers::*;
use crate::ids::GIDEONS_PHALANX;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Gideon's Phalanx: Create four 2/2 white Knight creature tokens with vigilance.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIDEONS_PHALANX, "Gideon's Phalanx", "{5}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("ori", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 4),
            // Spell mastery (an ability word, rule 207.2c), checked as the
            // spell resolves; the new Knights are among the creatures.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Indestructible),
            ),
        ]),
    )
}
