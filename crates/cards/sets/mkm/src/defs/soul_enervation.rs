use crate::helpers::drain;
use crate::ids::SOUL_ENERVATION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Soul Enervation: Flash
// When this enchantment enters, target creature gets -4/-4 until end of turn.
// Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOUL_ENERVATION, "Soul Enervation", "{3}{B}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::pump(0, -4, -4),
            )
            .with_text("When this enchantment enters, target creature gets -4/-4 until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .with_type(CardType::Creature),
                        ),
                ),
                vec![],
                drain(1),
            )
            .with_text("Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you gain 1 life."),
        )
}
