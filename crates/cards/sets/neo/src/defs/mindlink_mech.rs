use crate::ids::MINDLINK_MECH;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mindlink Mech: Flying
// Whenever this Vehicle becomes crewed for the first time each turn, until end of turn, this Vehicle becomes a copy of target nonlegendary creature that crewed it this turn, except it's 4/3, it's a Vehicle artifact in addition to its other types, and it has flying.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDLINK_MECH, "Mindlink Mech", "{2}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Crewed)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::NthAboutObject(1)),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .not_supertype(Supertype::Legendary)
                        .crewed_source(),
                )],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        power_toughness: Some((4, 3)),
                        add_types: vec![CardType::Artifact],
                        add_subtypes: vec!["Vehicle".into()],
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("Whenever this Vehicle becomes crewed for the first time each turn, until end of turn, this Vehicle becomes a copy of target nonlegendary creature that crewed it this turn, except it's 4/3, it's a Vehicle artifact in addition to its other types, and it has flying."),
        )
        .with_ability(Ability::crew(1))
}
