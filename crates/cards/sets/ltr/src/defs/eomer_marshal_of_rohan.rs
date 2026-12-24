use crate::helpers::*;
use crate::ids::EOMER_MARSHAL_OF_ROHAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;

// Éomer, Marshal of Rohan: Haste
// Whenever one or more other attacking legendary creatures you control die, untap all creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EOMER_MARSHAL_OF_ROHAN, "Éomer, Marshal of Rohan", "{2}{R}{R}", &["Human", "Knight"], 4, 4)
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::dies(
                creatures_you_control()
                    .supertype(Supertype::Legendary)
                    .attacking()
                    .other(),
            )),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever one or more other attacking legendary creatures you control die, untap all creatures you control. After this phase, there is an additional combat phase. This ability triggers only once each turn."),
    )
}
