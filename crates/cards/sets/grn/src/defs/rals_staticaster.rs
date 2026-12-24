use crate::helpers::*;
use crate::ids::RALS_STATICASTER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ral's Staticaster: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Whenever this creature attacks, if you control a Ral planeswalker, this creature gets +1/+0 for each card in your hand until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RALS_STATICASTER,
        "Ral's Staticaster",
        "{2}{U}{R}",
        &["Lizard", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Ral")
                    .you_control(),
                1,
            ),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: count(ObjectFilter::card_in_hand().you_control()),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, if you control a Ral planeswalker, this creature gets +1/+0 for each card in your hand until end of turn."),
    )
}
