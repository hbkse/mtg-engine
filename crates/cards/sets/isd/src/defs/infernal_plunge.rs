use crate::ids::INFERNAL_PLUNGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Infernal Plunge: As an additional cost to cast this spell, sacrifice a creature.
// Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFERNAL_PLUNGE, "Infernal Plunge", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Red,
                ManaType::Red,
                ManaType::Red,
            ])),
        )
}
