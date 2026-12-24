use crate::ids::GRID_MONITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::CardType::Creature;
use mtg_engine_core::target::ObjectFilter;

// Grid Monitor: You can't cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRID_MONITOR, "Grid Monitor", "{4}", &["Construct"], 4, 6)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with_type(Creature),
            casters: Who::You,
        }))
}
