use crate::helpers::*;
use crate::ids::CHALK_OUTLINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chalk Outline: Whenever one or more creature cards leave your graveyard, create a 2/2 white and blue Detective creature token, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHALK_OUTLINE, "Chalk Outline", "{3}{G}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Creature)
                            .token(false),
                    ),
            ),
            vec![],
            Effect::seq(vec![create_detective(1), Effect::investigate()]),
        )
        .with_text("Whenever one or more creature cards leave your graveyard, create a 2/2 white and blue Detective creature token, then investigate."),
    )
}
