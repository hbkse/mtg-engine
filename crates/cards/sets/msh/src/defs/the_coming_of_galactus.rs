use crate::helpers::*;
use crate::ids::THE_COMING_OF_GALACTUS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Coming of Galactus: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Destroy up to one target nonland permanent.
// II, III — Each opponent loses 2 life.
// IV — Create Galactus, a legendary 16/16 black Elder Alien creature token with flying, trample, and "Whenever Galactus attacks, destroy target land."
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_COMING_OF_GALACTUS, "The Coming of Galactus", "{2}{B}{B}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land)).optional()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I — Destroy up to one target nonland permanent."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("II, III — Each opponent loses 2 life."),
        )
        .with_ability(
            Ability::chapter(&[4], vec![], Effect::create_tokens(token("msh", token_ids::GALACTUS), 1))
                .with_text("IV — Create Galactus, a legendary 16/16 black Elder Alien creature token with flying, trample, and \"Whenever Galactus attacks, destroy target land.\""),
        )
}
