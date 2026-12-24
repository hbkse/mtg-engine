use crate::ids::CHITTERING_HARVESTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chittering Harvester: Mutate {4}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, each opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITTERING_HARVESTER,
        "Chittering Harvester",
        "{5}{B}",
        &["Nightmare"],
        4,
        6,
    )
    .mutate("{4}{B}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever this creature mutates, each opponent sacrifices a creature of their choice.",
        ),
    )
}
