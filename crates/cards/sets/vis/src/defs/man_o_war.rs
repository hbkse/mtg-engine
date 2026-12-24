use crate::ids::MAN_O_WAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Man-o'-War: When this creature enters, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAN_O_WAR, "Man-o'-War", "{2}{U}", &["Jellyfish"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature to its owner's hand."),
    )
}
