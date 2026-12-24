use crate::ids::AMPHIBIOUS_KAVU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Amphibious Kavu: Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures, this creature gets +3/+3 until end of turn.
// Rules 509.3a / 509.3c: once however many it blocks or is blocked by;
// 509.3f: judged as they block.
pub fn card() -> CardDefinition {
    let foe = ObjectFilter::creature()
        .color(Color::Blue)
        .color(Color::Black);
    CardDefinition::creature(AMPHIBIOUS_KAVU, "Amphibious Kavu", "{2}{G}", &["Kavu"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: Some(foe.clone()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        by: Some(foe),
                    },
                ]),
                vec![],
                Effect::pump_self(3, 3),
            )
            .with_text("Whenever this creature blocks or becomes blocked by one or more blue and/or black creatures, this creature gets +3/+3 until end of turn."),
        )
}
