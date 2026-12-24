use crate::ids::CONSTRICTING_TENDRILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Constricting Tendrils: Target creature gets -3/-0 until end of turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSTRICTING_TENDRILS, "Constricting Tendrils", "{U}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, 0))
        .with_ability(Ability::cycling("{2}"))
}
