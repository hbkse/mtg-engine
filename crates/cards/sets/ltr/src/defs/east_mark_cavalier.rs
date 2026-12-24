use crate::helpers::*;
use crate::ids::EAST_MARK_CAVALIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// East-Mark Cavalier: Vigilance
// Whenever this creature deals damage to a Goblin or Orc, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAST_MARK_CAVALIER,
        "East-Mark Cavalier",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .object(ObjectFilter::creature().subtype("Goblin").subtype("Orc")),
            ),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text(
            "Whenever this creature deals damage to a Goblin or Orc, destroy that creature.",
        ),
    )
}
