use crate::ids::CARRION_FEEDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Carrion Feeder: This creature can't block.
// Sacrifice a creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_FEEDER, "Carrion Feeder", "{B}", &["Zombie"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Sacrifice a creature: Put a +1/+1 counter on this creature."),
        )
}
