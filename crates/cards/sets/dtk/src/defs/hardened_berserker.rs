use crate::ids::HARDENED_BERSERKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hardened Berserker: Whenever this creature attacks, the next spell you cast this turn costs {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARDENED_BERSERKER, "Hardened Berserker", "{2}{R}", &["Human", "Berserker"], 3, 2)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::CostsLess { amount: 1, per: None, condition: None }),
            },
        )
        .with_text("Whenever this creature attacks, the next spell you cast this turn costs {1} less to cast."),
    )
}
