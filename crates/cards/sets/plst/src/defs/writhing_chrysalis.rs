use crate::helpers::*;
use crate::ids::WRITHING_CHRYSALIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Writhing Chrysalis: Devoid (This card has no color.)
// When you cast this spell, create two 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// Reach
// Whenever you sacrifice another Eldrazi, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRITHING_CHRYSALIS,
        "Writhing Chrysalis",
        "{2}{R}{G}",
        &["Eldrazi", "Drone"],
        2,
        3,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 2),
        )
        .with_text("When you cast this spell, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\""),
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(
                ObjectFilter::permanent()
                    .subtype("Eldrazi")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you sacrifice another Eldrazi, put a +1/+1 counter on this creature."),
    )
}
