use crate::helpers::*;
use crate::ids::TOADSTOOL_ADMIRER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Toadstool Admirer: Ward {2}
// {3}{G}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOADSTOOL_ADMIRER,
        "Toadstool Admirer",
        "{G}",
        &["Ouphe"],
        1,
        1,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::activated(vec![mana("{3}{G}")], vec![], plus_one(Objects::This, 1))
            .with_text("{3}{G}: Put a +1/+1 counter on this creature."),
    )
}
