use crate::ids::WINTER_ELADRIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Winter Eladrin: Gust of Wind — When this creature enters, return up to one other target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINTER_ELADRIN, "Winter Eladrin", "{2}{U}", &["Faerie", "Elf", "Wizard"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Gust of Wind — When this creature enters, return up to one other target creature to its owner's hand."),
    )
}
