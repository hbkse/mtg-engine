use crate::helpers::*;
use crate::ids::RESEARCH_THIEF;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Research Thief: Flash
// Flying
// Whenever an artifact creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESEARCH_THIEF,
        "Research Thief", "{4}{U}", &["Moonfolk", "Wizard"], 3, 3)
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an artifact creature you control deals combat damage to a player, draw a card."),
    )
}
