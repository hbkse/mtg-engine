use crate::ids::GIANT_FLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Giant Fly: Flying
// Whenever you sacrifice another permanent, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_FLY, "Giant Fly", "{2}{B}", &["Insect"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
                vec![],
                Effect::pump_self(1, 0),
            )
            .with_text("Whenever you sacrifice another permanent, this creature gets +1/+0 until end of turn."),
        )
}
