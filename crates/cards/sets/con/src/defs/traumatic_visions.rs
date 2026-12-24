use crate::ids::TRAUMATIC_VISIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Traumatic Visions: Counter target spell.
// Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAUMATIC_VISIONS, "Traumatic Visions", "{3}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .with_ability(Ability::typecycling("Basic land", "{1}{U}"))
}
