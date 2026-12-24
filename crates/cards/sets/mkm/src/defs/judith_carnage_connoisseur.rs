use crate::helpers::*;
use crate::ids::JUDITH_CARNAGE_CONNOISSEUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Judith, Carnage Connoisseur: Whenever you cast an instant or sorcery spell, choose one —
// • That spell gains deathtouch and lifelink.
// • Create a 2/2 red Imp creature token with "When this token dies, it deals 2 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUDITH_CARNAGE_CONNOISSEUR,
        "Judith, Carnage Connoisseur",
        "{3}{B}{R}",
        &["Human", "Shaman"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
                        Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
                    ]),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("mkm", token_ids::IMP), 1),
                ),
            ],
            false,
        )
        .with_text("Whenever you cast an instant or sorcery spell, choose one —\n• That spell gains deathtouch and lifelink.\n• Create a 2/2 red Imp creature token with \"When this token dies, it deals 2 damage to each opponent.\""),
    )
}
