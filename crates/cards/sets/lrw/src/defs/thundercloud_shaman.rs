use crate::helpers::*;
use crate::ids::THUNDERCLOUD_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thundercloud Shaman: When this creature enters, it deals damage equal to the number of Giants you control to each non-Giant creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERCLOUD_SHAMAN,
        "Thundercloud Shaman",
        "{3}{R}{R}",
        &["Giant", "Shaman"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().not_subtype("Giant")),
            // Counted as it resolves.
            amount: count(ObjectFilter::permanent().subtype("Giant").you_control()),
        })
        .with_text("When this creature enters, it deals damage equal to the number of Giants you control to each non-Giant creature."),
    )
}
