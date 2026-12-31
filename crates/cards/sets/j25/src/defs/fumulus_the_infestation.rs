use crate::helpers::*;
use crate::ids::FUMULUS_THE_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fumulus, the Infestation: Flying, deathtouch
// Whenever a player sacrifices a nontoken creature, create a 1/1 black Insect creature token with flying.
// Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUMULUS_THE_INFESTATION,
        "Fumulus, the Infestation",
        "{3}{B}",
        &["Vampire", "Insect"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::creature().token(false)),
            vec![],
            Effect::create_tokens(token("j25", token_ids::INSECT_1_1_BLACK_FLYING), 1),
        )
        .with_text("Whenever a player sacrifices a nontoken creature, create a 1/1 black Insect creature token with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::permanent()
                    .subtype("Insect")
                    .subtype("Leech")
                    .subtype("Slug")
                    .subtype("Worm")
                    .you_control(),
            ),
            vec![],
            // Two-player exactness: the defending player is the opponent.
            Effect::seq(vec![lose(1, PlayerRef::EachOpponent), Effect::gain_life(1)]),
        )
        .with_text("Whenever an Insect, Leech, Slug, or Worm you control attacks, defending player loses 1 life and you gain 1 life."),
    )
}
