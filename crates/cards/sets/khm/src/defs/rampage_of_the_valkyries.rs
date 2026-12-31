use crate::helpers::*;
use crate::ids::RAMPAGE_OF_THE_VALKYRIES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rampage of the Valkyries: When this enchantment enters, create a 4/4 white Angel creature token with flying and vigilance.
// Whenever an Angel you control dies, each other player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        RAMPAGE_OF_THE_VALKYRIES,
        "Rampage of the Valkyries",
        "{3}{W}{B}",
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("khm", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
            1,
        ))
        .with_text("When this enchantment enters, create a 4/4 white Angel creature token with flying and vigilance."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Angel")),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an Angel you control dies, each other player sacrifices a creature of their choice."),
    )
}
