use crate::ids::BURNING_OIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning Oil: Burning Oil deals 3 damage to target attacking or blocking creature.
// Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURNING_OIL, "Burning Oil", "{1}{R}")
        .with_ability(Ability::flashback("{3}{W}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(3, 0),
        )
}
