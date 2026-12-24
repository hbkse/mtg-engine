use crate::helpers::*;
use crate::ids::SUMMON_KNIGHTS_OF_ROUND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Summon: Knights of Round: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after V.)
// I, II, III, IV — Create three 2/2 white Knight creature tokens.
// V — Ultimate End — Other creatures you control get +2/+2 until end of turn. Put an indestructible counter on each of them.
// Indestructible
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::saga(SUMMON_KNIGHTS_OF_ROUND, "Summon: Knights of Round", "{6}{W}{W}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Knight"])
        .with_pt(3, 3)
        .with_keywords(&[Indestructible])
        .with_ability(
            Ability::chapter(
                &[1, 2, 3, 4],
                vec![],
                Effect::create_tokens(token("fin", token_ids::KNIGHT_2_2_WHITE), 3),
            )
            .with_text("I, II, III, IV — Create three 2/2 white Knight creature tokens."),
        )
        .with_ability(
            Ability::chapter(
                &[5],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: others(),
                        power: mtg_engine_core::effect::Amount::Fixed(2),
                        toughness: mtg_engine_core::effect::Amount::Fixed(2),
                    },
                    put_counters(others(), named("indestructible"), 1),
                ]),
            )
            .with_text("V — Ultimate End — Other creatures you control get +2/+2 until end of turn. Put an indestructible counter on each of them."),
        )
}
