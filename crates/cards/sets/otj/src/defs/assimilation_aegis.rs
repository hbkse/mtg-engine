use crate::ids::ASSIMILATION_AEGIS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assimilation Aegis: When this Equipment enters, exile up to one target creature until this Equipment leaves the battlefield.
// Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, that creature becomes a copy of a creature card exiled with this Equipment.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ASSIMILATION_AEGIS, "Assimilation Aegis", "{1}{W}{U}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this Equipment enters, exile up to one target creature until this Equipment leaves the battlefield."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::BecameAttached)
                        .object(ObjectFilter::creature())
                        .source(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::seq(vec![
                    // "A creature card exiled with this Equipment": chosen
                    // as it resolves when there are several (ruling).
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .exiled_with_source()
                            .with_type(CardType::Creature),
                        1,
                    ).named("chosen"),
                    // Rule 611.2b: over once the Equipment isn't attached to
                    // it.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::permanent()
                                .has_attached(ObjectFilter::attached_self()),
                        },
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::Triggering,
                            of: Objects::named("chosen"),
                            except: CopyExceptions::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        }),
                    },
                ]),
            )
            .with_text("Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, that creature becomes a copy of a creature card exiled with this Equipment."),
        )
}
