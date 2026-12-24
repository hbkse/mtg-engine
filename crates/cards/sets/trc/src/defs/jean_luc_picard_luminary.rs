use crate::helpers::*;
use crate::ids::JEAN_LUC_PICARD_LUMINARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jean-Luc Picard, Luminary: Whenever another historic permanent you control with mana value 3 or greater enters, draw a card. (Artifacts, legendaries, and Sagas are historic.)
// Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on up to one other target creature and two charge counters on up to one target Spacecraft.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEAN_LUC_PICARD_LUMINARY,
        "Jean-Luc Picard, Luminary",
        "{1}{U}{R}{W}",
        &["Human", "Officer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .historic()
                    .min_mana_value(3)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever another historic permanent you control with mana value 3 or greater enters, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![
                TargetSpec::creature().other().optional(),
                // A second "target" (rule 115.3): it may be the same Spacecraft
                // creature.
                TargetSpec::object(ObjectFilter::permanent().subtype("Spacecraft"))
                    .separate_word()
                    .optional(),
            ],
            Effect::seq(vec![
                plus_counter(0),
                put_counters(Objects::Target(1), charge(), 2),
            ]),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on up to one other target creature and two charge counters on up to one target Spacecraft."),
    )
}
