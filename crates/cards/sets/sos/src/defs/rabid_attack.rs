use crate::ids::RABID_ATTACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rabid Attack: Until end of turn, any number of target creatures you control each get +1/+0 and gain "When this creature dies, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RABID_ATTACK, "Rabid Attack", "{1}{B}").spell(
        vec![TargetSpec::creature().you_control().any_number()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_ability(
                Objects::EachTarget,
                Ability::when_dies(Effect::draw(1))
                    .with_text("When this creature dies, draw a card."),
            ),
        ]),
    )
}
