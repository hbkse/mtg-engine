use crate::helpers::*;
use crate::ids::PINNACLE_STARCAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Pinnacle Starcage: When this artifact enters, exile all artifacts and creatures with mana value 2 or less until this artifact leaves the battlefield.
// {6}{W}{W}: Put each card exiled with this artifact into its owner's graveyard, then create a 2/2 colorless Robot artifact creature token for each card put into a graveyard this way. Sacrifice this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PINNACLE_STARCAGE, "Pinnacle Starcage", "{1}{W}{W}")
        .with_ability(
            Ability::when_enters(Effect::Exile {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .max_mana_value(2),
                ),
                until_source_leaves: true,
            })
            .with_text("When this artifact enters, exile all artifacts and creatures with mana value 2 or less until this artifact leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{6}{W}{W}").unwrap())],
                vec![],
                Effect::seq(vec![
                    // Rules 607.2a / 610.3: the cards it exiled until it
                    // leaves are exiled with it.
                    Effect::PutIntoGraveyard(Objects::ExiledWithThis).named("put away"),
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
                        count: Amount::named("put away"),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    },
                    Effect::sacrifice(Objects::This),
                ]),
            )
            .with_text("{6}{W}{W}: Put each card exiled with this artifact into its owner's graveyard, then create a 2/2 colorless Robot artifact creature token for each card put into a graveyard this way. Sacrifice this artifact."),
        )
}
