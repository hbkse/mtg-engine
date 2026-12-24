use crate::helpers::*;
use crate::ids::PTERAMANDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pteramander: Flying
// {7}{U}: Adapt 4. This ability costs {1} less to activate for each instant and sorcery card in your graveyard. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PTERAMANDER,
        "Pteramander",
        "{U}",
        &["Salamander", "Drake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(instant_or_sorcery_in_your_graveyard())),
            ..ActivatedAbility::new(vec![mana("{7}{U}")], vec![], Effect::adapt(4))
        })
        .with_text("{7}{U}: Adapt 4. This ability costs {1} less to activate for each instant and sorcery card in your graveyard."),
    )
}
