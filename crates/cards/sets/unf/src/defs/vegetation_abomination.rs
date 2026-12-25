use crate::helpers::*;
use crate::ids::VEGETATION_ABOMINATION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Vegetation Abomination: Deathtouch
// {T}, Sacrifice this creature: Roll a six-sided die. You gain life equal to the result.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEGETATION_ABOMINATION, "Vegetation Abomination", "{2}{G}", &["Plant", "Mutant", "Food"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(6, vec![]).named("result"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("result"),
                    },
                ]),
            )
            .with_text("{T}, Sacrifice this creature: Roll a six-sided die. You gain life equal to the result."),
        )
}
