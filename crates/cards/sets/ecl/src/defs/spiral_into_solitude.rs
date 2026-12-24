use crate::ids::SPIRAL_INTO_SOLITUDE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Spiral into Solitude: Enchant creature
// Enchanted creature can't attack or block.
// {1}{W}, Blight 1, Sacrifice this Aura: Exile enchanted creature. (To blight 1, put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIRAL_INTO_SOLITUDE,
        "Spiral into Solitude",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{1}{W}").unwrap()),
                Cost::Blight(1),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::Exile {
                what: Objects::Attached,
                until_source_leaves: false,
            },
        )
        .with_text("{1}{W}, Blight 1, Sacrifice this Aura: Exile enchanted creature."),
    )
}
