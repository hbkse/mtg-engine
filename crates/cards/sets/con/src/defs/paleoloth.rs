use crate::helpers::*;
use crate::ids::PALEOLOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Paleoloth: Whenever another creature you control with power 5 or greater enters, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALEOLOTH, "Paleoloth", "{4}{G}{G}", &["Beast"], 5, 5).with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(5).other()),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever another creature you control with power 5 or greater enters, you may return target creature card from your graveyard to your hand."),
    )
}
