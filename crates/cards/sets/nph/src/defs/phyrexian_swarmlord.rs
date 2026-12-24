use crate::helpers::*;
use crate::ids::PHYREXIAN_SWARMLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Phyrexian Swarmlord: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// At the beginning of your upkeep, create a 1/1 green Phyrexian Insect creature token with infect for each poison counter your opponents have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_SWARMLORD,
        "Phyrexian Swarmlord",
        "{4}{G}{G}",
        &["Phyrexian", "Insect", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("nph", token_ids::INSECT_1_1_GREEN_INFECT),
                Amount::poison_counters(PlayerRef::EachOpponent),
            ),
        )
        .with_text("At the beginning of your upkeep, create a 1/1 green Phyrexian Insect creature token with infect for each poison counter your opponents have."),
    )
}
