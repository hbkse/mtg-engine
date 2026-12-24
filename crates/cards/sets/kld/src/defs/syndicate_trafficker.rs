use crate::helpers::*;
use crate::ids::SYNDICATE_TRAFFICKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Syndicate Trafficker: {1}, Sacrifice an artifact: Put a +1/+1 counter on this creature. It gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_TRAFFICKER,
        "Syndicate Trafficker",
        "{1}{B}",
        &["Aetherborn", "Rogue"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Indestructible),
            ]),
        )
        .with_text("{1}, Sacrifice an artifact: Put a +1/+1 counter on this creature. It gains indestructible until end of turn."),
    )
}
