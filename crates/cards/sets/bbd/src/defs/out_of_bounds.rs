use crate::ids::OUT_OF_BOUNDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Out of Bounds: Assist (Another player can pay up to {3} of this spell's cost.)
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUT_OF_BOUNDS, "Out of Bounds", "{3}{U}")
        .with_ability(Ability::assist())
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
