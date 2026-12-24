use crate::helpers::*;
use crate::ids::KING_MACAR_THE_GOLD_CURSED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// King Macar, the Gold-Cursed: Inspired — Whenever King Macar becomes untapped, you may exile target creature. If you do, create a Gold token. (It's an artifact with "Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KING_MACAR_THE_GOLD_CURSED,
        "King Macar, the Gold-Cursed",
        "{2}{B}{B}",
        &["Human", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::create_tokens(token("bng", token_ids::GOLD), 1),
                ])),
            },
        )
        .with_text("Inspired — Whenever King Macar becomes untapped, you may exile target creature. If you do, create a Gold token."),
    )
}
