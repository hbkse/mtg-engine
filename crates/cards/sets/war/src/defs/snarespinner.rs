use crate::ids::SNARESPINNER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Snarespinner: Reach
// Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNARESPINNER, "Snarespinner", "{1}{G}", &["Spider"], 1, 3)
        .with_keywords(&[Reach])
        .with_ability(
            // Rule 509.3b: judged as it blocks.
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature().with_keyword(Flying)),
                },
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn."),
        )
}
