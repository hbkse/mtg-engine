use crate::ids::DWARVEN_BERSERKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dwarven Berserker: Whenever this creature becomes blocked, it gets +3/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_BERSERKER,
        "Dwarven Berserker",
        "{1}{R}",
        &["Dwarf", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 0),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Whenever this creature becomes blocked, it gets +3/+0 and gains trample until end of turn."),
    )
}
