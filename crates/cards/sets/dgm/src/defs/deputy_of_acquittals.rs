use crate::helpers::*;
use crate::ids::DEPUTY_OF_ACQUITTALS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deputy of Acquittals: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, you may return another target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEPUTY_OF_ACQUITTALS, "Deputy of Acquittals", "{W}{U}", &["Human", "Wizard"], 2, 2).with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return another target creature you control to its owner's hand."),
        )
}
