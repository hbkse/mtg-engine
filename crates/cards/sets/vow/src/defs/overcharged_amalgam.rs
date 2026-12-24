use crate::ids::OVERCHARGED_AMALGAM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Overcharged Amalgam: Flash
// Flying
// Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, counter target spell, activated ability, or triggered ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OVERCHARGED_AMALGAM, "Overcharged Amalgam", "{2}{U}{U}", &["Zombie", "Horror"], 3, 3)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(Ability::exploit())
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(ObjectFilter::spell()),
                    TargetFilter::stack_ability(ControllerFilter::Any),
                ]))],
                Effect::counter(0),
            )
            .with_text("When this creature exploits a creature, counter target spell, activated ability, or triggered ability."),
        )
}
