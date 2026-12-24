use crate::helpers::*;
use crate::ids::TRIAL_OF_SOLIDARITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Trial of Solidarity: When this enchantment enters, creatures you control get +2/+1 and gain vigilance until end of turn.
// When a Cartouche you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRIAL_OF_SOLIDARITY, "Trial of Solidarity", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Vigilance,
                    ),
                ]),
            )
            .with_text("When this enchantment enters, creatures you control get +2/+1 and gain vigilance until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Cartouche").you_control()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When a Cartouche you control enters, return this enchantment to its owner's hand."),
        )
}
