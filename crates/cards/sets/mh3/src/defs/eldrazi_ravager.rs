use crate::helpers::*;
use crate::ids::ELDRAZI_RAVAGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eldrazi Ravager: Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)
// Sacrifice two Eldrazi: Return this card from your graveyard to your hand.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELDRAZI_RAVAGER,
        "Eldrazi Ravager",
        "{5}{C}",
        &["Eldrazi"],
        6,
        6,
    )
    .with_ability(Ability::annihilator(1))
    .with_ability(
        activated(
            vec![Cost::sacrifice_permanents(
                ObjectFilter::permanent().subtype("Eldrazi").you_control(),
                2,
                vec![],
            )],
            vec![],
            Effect::ReturnToHand(Objects::This),
            false,
            true,
            None,
        )
        .with_text("Sacrifice two Eldrazi: Return this card from your graveyard to your hand."),
    )
    .with_ability(Ability::cycling("{2}"))
}
