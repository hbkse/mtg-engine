use crate::ids::ABYSSAL_GORESTALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Abyssal Gorestalker: When this creature enters, each player sacrifices two creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_GORESTALKER,
        "Abyssal Gorestalker",
        "{4}{B}{B}",
        &["Horror"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(2),
        })
        .with_text(
            "When this creature enters, each player sacrifices two creatures of their choice.",
        ),
    )
}
