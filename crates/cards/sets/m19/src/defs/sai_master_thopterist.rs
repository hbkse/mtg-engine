use crate::helpers::*;
use crate::ids::SAI_MASTER_THOPTERIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sai, Master Thopterist: Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying.
// {1}{U}, Sacrifice two artifacts: Draw a card.
pub fn card() -> CardDefinition {
    let artifact = || Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact));
    CardDefinition::creature(
        SAI_MASTER_THOPTERIST,
        "Sai, Master Thopterist",
        "{2}{U}",
        &["Human", "Artificer"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(Artifact)),
            vec![],
            Effect::create_tokens(token("m19", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{U}"), artifact(), artifact()], vec![], Effect::draw(1))
            .with_text("{1}{U}, Sacrifice two artifacts: Draw a card."),
    )
}
