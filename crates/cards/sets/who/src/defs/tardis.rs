use crate::helpers::you_control_one;
use crate::ids::TARDIS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// TARDIS: Flying
// Whenever this Vehicle attacks, if you control a Time Lord, the next spell you cast this turn has cascade and you may planeswalk.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TARDIS, "TARDIS", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                you_control_one(ObjectFilter::permanent().subtype("Time Lord").you_control()),
                vec![],
                // Outside Planechase "you may planeswalk" does nothing.
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::cascade()),
                },
            )
            .with_text("Whenever this Vehicle attacks, if you control a Time Lord, the next spell you cast this turn has cascade and you may planeswalk."),
        )
        .with_ability(Ability::crew(2))
}
