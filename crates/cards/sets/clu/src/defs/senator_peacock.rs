use crate::helpers::*;
use crate::ids::SENATOR_PEACOCK;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Senator Peacock: Artifacts you control are Clues in addition to their other types and have "{2}, Sacrifice this artifact: Draw a card."
// Whenever you sacrifice a Clue, target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENATOR_PEACOCK,
        "Senator Peacock",
        "{3}{U}{U}",
        &["Human", "Advisor"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Clue".into()],
            add_abilities: vec![
                Ability::activated(
                    vec![mana("{2}"), Cost::SacrificeThis],
                    vec![],
                    Effect::draw(1),
                )
                .with_text("{2}, Sacrifice this artifact: Draw a card."),
            ],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever you sacrifice a Clue, target creature can't be blocked this turn."),
    )
}
