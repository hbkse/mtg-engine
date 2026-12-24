use crate::ids::HURLOON_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hurloon Shaman: When this creature dies, each player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HURLOON_SHAMAN,
        "Hurloon Shaman",
        "{1}{R}{R}",
        &["Minotaur", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature dies, each player sacrifices a land of their choice."),
    )
}
