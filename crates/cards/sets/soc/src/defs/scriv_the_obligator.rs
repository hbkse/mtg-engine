use crate::helpers::*;
use crate::ids::SCRIV_THE_OBLIGATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scriv, the Obligator: Flying, deathtouch
// Whenever Scriv enters or attacks, create a white Aura enchantment token named Contract attached to target creature an opponent controls. The token has enchant creature and "Whenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRIV_THE_OBLIGATOR,
        "Scriv, the Obligator",
        "{2}{W}{B}",
        &["Inkling", "Bird"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().opponent_controls()],
            // Rule 303.4i: none if it can't legally enchant the creature.
            Effect::create_tokens(token("soc", token_ids::CONTRACT), 1)
                .attached_to(Objects::Target(0)),
        )
        .with_text("Whenever Scriv enters or attacks, create a white Aura enchantment token named Contract attached to target creature an opponent controls. The token has enchant creature and \"Whenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life.\""),
    )
}
