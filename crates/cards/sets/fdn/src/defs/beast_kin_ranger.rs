use crate::helpers::*;
use crate::ids::BEAST_KIN_RANGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Beast-Kin Ranger: Trample. Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEAST_KIN_RANGER,
        "Beast-Kin Ranger",
        "{2}{G}",
        &["Elf", "Ranger"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::triggered(
        another_creature_enters(),
        vec![],
        Effect::Pump {
            what: Objects::This,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ).with_text("Whenever another creature you control enters, this creature gets +1/+0 until end of turn."))
}
