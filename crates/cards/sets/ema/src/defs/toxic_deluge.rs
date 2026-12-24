use crate::ids::TOXIC_DELUGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Toxic Deluge: As an additional cost to cast this spell, pay X life.
// All creatures get -X/-X until end of turn.
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::sorcery(TOXIC_DELUGE, "Toxic Deluge", "{2}{B}")
        // Rule 107.3: X is chosen as the additional cost is announced.
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: minus_x(),
                toughness: minus_x(),
            },
        )
}
