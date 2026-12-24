use crate::ids::VAMPIRE_HOUNDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vampire Hounds: Discard a creature card: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_HOUNDS,
        "Vampire Hounds",
        "{2}{B}",
        &["Vampire", "Dog"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Creature),
            )],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Discard a creature card: This creature gets +2/+2 until end of turn."),
    )
}
