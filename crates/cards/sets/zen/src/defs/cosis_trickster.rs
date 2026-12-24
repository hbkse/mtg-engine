use crate::ids::COSIS_TRICKSTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cosi's Trickster: Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COSIS_TRICKSTER, "Cosi's Trickster", "{U}", &["Merfolk", "Wizard"], 1, 1)
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::shuffles(mtg_engine_core::ability::Who::Opponent),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: mtg_engine_core::effect::Objects::This,
                        counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                        count: mtg_engine_core::effect::Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature."),
        )
}
