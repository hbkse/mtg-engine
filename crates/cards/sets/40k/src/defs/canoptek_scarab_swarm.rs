use crate::helpers::*;
use crate::ids::CANOPTEK_SCARAB_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Canoptek Scarab Swarm: Flying
// Feeder Mandibles — When this creature enters, exile target player's graveyard. For each artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANOPTEK_SCARAB_SWARM,
        "Canoptek Scarab Swarm",
        "{4}",
        &["Insect"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                ))
                .named("exiled"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("40k", token_ids::INSECT_1_1_COLORLESS),
                    count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[CardType::Artifact, CardType::Land])
                            .among(Objects::named("exiled")),
                    ),
                ),
            ]),
        )
        .with_text("Feeder Mandibles — When this creature enters, exile target player's graveyard. For each artifact or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying."),
    )
}
