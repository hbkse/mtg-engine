use crate::helpers::*;
use crate::ids::SYR_ELENORA_THE_DISCERNING;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Syr Elenora, the Discerning: Syr Elenora's power is equal to the number of cards in your hand.
// When Syr Elenora enters, draw a card.
// Spells your opponents cast that target Syr Elenora cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYR_ELENORA_THE_DISCERNING,
        "Syr Elenora, the Discerning",
        "{3}{U}{U}",
        &["Human", "Knight"],
        0,
        4,
    )
    .legendary()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You)),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When Syr Elenora enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore {
        casters: Who::Opponent,
        amount: 2,
    }))
}
