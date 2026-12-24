use crate::helpers::*;
use crate::ids::INFERNO_JET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inferno Jet: Inferno Jet deals 6 damage to target opponent or planeswalker.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFERNO_JET, "Inferno Jet", "{5}{R}")
        .spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::damage(6, 0),
        )
        .with_ability(Ability::cycling("{2}"))
}
