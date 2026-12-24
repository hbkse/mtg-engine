use crate::ids::SKYSTINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skystinger: Reach
// Whenever this creature blocks a creature with flying, this creature gets +5/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSTINGER, "Skystinger", "{2}{G}", &["Insect", "Warrior"], 3, 3)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                // Rule 509.3b: once for each creature with flying it blocks.
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                },
                vec![],
                Effect::pump_self(5, 0),
            )
            .with_text("Whenever this creature blocks a creature with flying, this creature gets +5/+0 until end of turn."),
        )
}
