use crate::ids::CASE_OF_THE_GORGONS_KISS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Case of the Gorgon's Kiss: When this Case enters, destroy up to one target creature that was dealt damage this turn.
// To solve — Three or more creature cards were put into graveyards from anywhere this turn. (If unsolved, solve at the beginning of your end step.)
// Solved — This Case is a 4/4 Gorgon creature with deathtouch and lifelink in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_GORGONS_KISS, "Case of the Gorgon's Kiss", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt),
                        EventRole::Object,
                    ))
                    .optional(),
                ],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this Case enters, destroy up to one target creature that was dealt damage this turn."),
        )
        .to_solve(
            "Three or more creature cards were put into graveyards from anywhere this turn.",
            Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with(Predicate::Type(vec![CardType::Creature]))
                                .token(false),
                        ),
                    window: Window::ThisTurn,
                },
                n: 3,
            },
        )
        .solved(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Gorgon".into()],
                set_base_pt: Some((4, 4)),
                add_abilities: vec![
                    Ability::Keyword(Keyword::Deathtouch),
                    Ability::Keyword(Keyword::Lifelink),
                ],
                ..Default::default()
            },
        }))
}
