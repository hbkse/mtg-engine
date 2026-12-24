use crate::ids::SKEWER_THE_CRITICS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Skewer the Critics: Spectacle {R} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// Skewer the Critics deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKEWER_THE_CRITICS, "Skewer the Critics", "{2}{R}")
        .with_ability(Ability::spectacle("{R}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
