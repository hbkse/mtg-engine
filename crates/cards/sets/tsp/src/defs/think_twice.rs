use crate::ids::THINK_TWICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Think Twice: Draw a card. Flashback {2}{U}
pub fn card() -> CardDefinition {
    CardDefinition::instant(THINK_TWICE, "Think Twice", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::flashback("{2}{U}"))
}
