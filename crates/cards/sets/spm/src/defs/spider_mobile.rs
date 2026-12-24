use crate::helpers::*;
use crate::ids::SPIDER_MOBILE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spider-Mobile: Trample
// Whenever this Vehicle attacks or blocks, it gets +1/+1 until end of turn for each Spider you control.
// Crew 2
pub fn card() -> CardDefinition {
    let spiders = || count(ObjectFilter::permanent().subtype("Spider").you_control());
    CardDefinition::artifact(SPIDER_MOBILE, "Spider-Mobile", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: spiders(),
                    toughness: spiders(),
                },
            )
            .with_text("Whenever this Vehicle attacks or blocks, it gets +1/+1 until end of turn for each Spider you control."),
        )
        .with_ability(Ability::crew(2))
}
