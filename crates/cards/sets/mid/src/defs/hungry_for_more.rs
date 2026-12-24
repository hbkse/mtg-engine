use crate::helpers::*;
use crate::ids::HUNGRY_FOR_MORE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hungry for More: Create a 3/1 black and red Vampire creature token with trample, lifelink, and haste. Sacrifice it at the beginning of the next end step.
// Flashback {1}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNGRY_FOR_MORE, "Hungry for More", "{B}{R}")
        .with_ability(Ability::flashback("{1}{B}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mid", token_ids::VAMPIRE_3_1_BLACK_RED), 1)
                    .named("created"),
                // Rule 603.7: a delayed trigger about that token only.
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
}
