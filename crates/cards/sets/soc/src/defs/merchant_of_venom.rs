use crate::helpers::*;
use crate::ids::MERCHANT_OF_VENOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Merchant of Venom: Menace
// When this creature enters, each player sacrifices a creature of their choice.
// Whenever a player sacrifices a permanent, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCHANT_OF_VENOM,
        "Merchant of Venom",
        "{3}{B}",
        &["Cat", "Warlock"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, each player sacrifices a creature of their choice."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever a player sacrifices a permanent, put a +1/+1 counter on this creature.",
        ),
    )
}
