use crate::helpers::*;
use crate::ids::CULT_OF_THE_WAXING_MOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Cult of the Waxing Moon: Whenever a permanent you control transforms into a non-Human creature, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULT_OF_THE_WAXING_MOON,
        "Cult of the Waxing Moon",
        "{4}{G}",
        &["Human", "Shaman"],
        5,
        4,
    )
    // Rule 701.27: judged as the permanent is after it transforms.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Transformed).object(
                    ObjectFilter::permanent()
                        .you_control()
                        .with_type(CardType::Creature)
                        .with(Predicate::Not(Box::new(Predicate::Subtype(vec![
                            "Human".into(),
                        ])))),
                ),
            ),
            vec![],
            Effect::create_tokens(token("soi", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("Whenever a permanent you control transforms into a non-Human creature, create a 2/2 green Wolf creature token."),
    )
}
