use crate::helpers::*;
use crate::ids::DWARVEN_MINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Miner: {2}{R}, {T}: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_MINER, "Dwarven Miner", "{1}{R}", &["Dwarf"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{2}{R}, {T}: Destroy target nonbasic land."),
        )
}
