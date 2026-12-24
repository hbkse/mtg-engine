use crate::helpers::creatures_you_control;
use crate::ids::ONDU_KNOTMASTER_THROW_A_LINE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ondu Knotmaster: Lifelink
// Whenever another modified creature you control dies, put two +1/+1 counters on this creature.
// // Throw a Line: Distribute two +1/+1 counters among one or two target creatures. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONDU_KNOTMASTER_THROW_A_LINE, "Ondu Knotmaster", "{2}{W}{B}", &["Kor", "Rogue"], 2, 2)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                // Rules 700.9 / 603.10a: modified as it last existed.
                Trigger::dies(creatures_you_control().modified(true).other()),
                vec![],
                Effect::plus_one_counters_on_self(2),
            )
            .with_text("Whenever another modified creature you control dies, put two +1/+1 counters on this creature."),
        )
        .with_adventure(
            CardDefinition::sorcery(ONDU_KNOTMASTER_THROW_A_LINE, "Throw a Line", "{W}{B}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![TargetSpec::creature().divided_among_at_most(2, 2)],
                    Effect::PutCounters {
                        on: Objects::EachTarget,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Listings,
                    },
                ),
        )
}
