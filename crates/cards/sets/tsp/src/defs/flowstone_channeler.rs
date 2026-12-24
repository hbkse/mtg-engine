use crate::helpers::*;
use crate::ids::FLOWSTONE_CHANNELER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flowstone Channeler: {1}{R}, {T}, Discard a card: Target creature gets +1/-1 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_CHANNELER,
        "Flowstone Channeler",
        "{2}{R}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{R}")), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, -1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("{1}{R}, {T}, Discard a card: Target creature gets +1/-1 and gains haste until end of turn."),
    )
}
