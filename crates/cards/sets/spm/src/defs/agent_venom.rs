use crate::helpers::*;
use crate::ids::AGENT_VENOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Agent Venom: Flash
// Menace
// Whenever another nontoken creature you control dies, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_VENOM,
        "Agent Venom",
        "{2}{B}",
        &["Symbiote", "Soldier", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().other().token(false)),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Whenever another nontoken creature you control dies, you draw a card and lose 1 life.",
        ),
    )
}
