use crate::ids::WASTELAND_RAIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Wasteland Raider: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// When this creature enters, each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WASTELAND_RAIDER,
        "Wasteland Raider",
        "{2}{B}{B}",
        &["Human", "Mercenary"],
        4,
        3,
    )
    .squad("{2}")
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, each player sacrifices a creature of their choice."),
    )
}
