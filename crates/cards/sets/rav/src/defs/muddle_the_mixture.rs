use crate::helpers::*;
use crate::ids::MUDDLE_THE_MIXTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Muddle the Mixture: Counter target instant or sorcery spell.
// Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUDDLE_THE_MIXTURE, "Muddle the Mixture", "{U}{U}")
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::counter(0),
        )
        .with_ability(Ability::transmute("{1}{U}{U}"))
}
