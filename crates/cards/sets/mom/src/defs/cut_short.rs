use crate::ids::CUT_SHORT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Cut Short: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target planeswalker that was activated this turn or tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUT_SHORT, "Cut Short", "{2}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                // Ruling: any ability of it activated this turn, a mana
                // ability included.
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .events_this_turn(
                        EventFilter::new(EventKind::AbilityActivated)
                            .with(EventPredicate::IncludingManaAbilities),
                        EventRole::Source,
                    ),
                ObjectFilter::creature().tapped(true),
            ]))],
            Effect::Destroy(Objects::Target(0)),
        )
}
