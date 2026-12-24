use crate::ids::CRIMSON_ROC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crimson Roc: Flying
// Whenever this creature blocks a creature without flying, this creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRIMSON_ROC, "Crimson Roc", "{4}{R}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                },
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ]),
            )
            .with_text("Whenever this creature blocks a creature without flying, this creature gets +1/+0 and gains first strike until end of turn."),
        )
}
