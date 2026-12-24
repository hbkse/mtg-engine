use crate::ids::DISMISSIVE_DENIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dismissive Denial: Counter target spell.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISMISSIVE_DENIAL, "Dismissive Denial", "{2}{U}{U}")
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
