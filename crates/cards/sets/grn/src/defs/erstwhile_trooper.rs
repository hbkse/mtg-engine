use crate::ids::ERSTWHILE_TROOPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Erstwhile Trooper: Discard a creature card: This creature gets +2/+2 and gains trample until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERSTWHILE_TROOPER,
        "Erstwhile Trooper",
        "{1}{B}{G}",
        &["Zombie", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Creature),
            )],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 2),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
        )
        .with_text("Discard a creature card: This creature gets +2/+2 and gains trample until end of turn. Activate only once each turn."),
    )
}
