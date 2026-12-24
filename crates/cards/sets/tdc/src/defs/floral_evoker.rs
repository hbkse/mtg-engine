use crate::helpers::*;
use crate::ids::FLORAL_EVOKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Floral Evoker: Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// {G}, Discard a creature card: Return target land card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLORAL_EVOKER, "Floral Evoker", "{2}{G}", &["Snake", "Druid"], 2, 3)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::plus_one_counters_on_self(1)).with_text(
                "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Land),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("{G}, Discard a creature card: Return target land card from your graveyard to the battlefield tapped."),
        )
}
