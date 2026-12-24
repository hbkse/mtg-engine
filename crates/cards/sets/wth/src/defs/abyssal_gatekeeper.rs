use crate::ids::ABYSSAL_GATEKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Abyssal Gatekeeper: When this creature dies, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_GATEKEEPER,
        "Abyssal Gatekeeper",
        "{1}{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature dies, each player sacrifices a creature of their choice."),
    )
}
