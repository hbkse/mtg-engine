use crate::ids::DEMONIC_APPETITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Demonic Appetite: Enchant creature you control
// Enchanted creature gets +3/+3.
// At the beginning of your upkeep, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEMONIC_APPETITE,
        "Demonic Appetite",
        "{B}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature."),
    )
}
