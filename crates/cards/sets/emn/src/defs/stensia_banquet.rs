use crate::helpers::*;
use crate::ids::STENSIA_BANQUET;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Stensia Banquet: Stensia Banquet deals damage to target opponent or planeswalker equal to the number of Vampires you control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STENSIA_BANQUET, "Stensia Banquet", "{2}{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Player(ControllerFilter::Opponent),
            TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
        ]))],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Vampire").you_control()),
            },
            Effect::draw(1),
        ]),
    )
}
