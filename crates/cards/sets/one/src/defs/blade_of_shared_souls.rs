use crate::helpers::*;
use crate::ids::BLADE_OF_SHARED_SOULS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blade of Shared Souls: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, you may have that creature become a copy of another target creature you control.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLADE_OF_SHARED_SOULS, "Blade of Shared Souls", "{2}{U}", "{2}")
        .with_ability(for_mirrodin())
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::BecameAttached)
                        .object(ObjectFilter::creature())
                        .source(ObjectFilter::attached_self()),
                ),
                // "Another target creature you control": other than the
                // creature it became attached to.
                vec![TargetSpec::object(
                    creatures_you_control().other_than(Objects::Triggering),
                )],
                Effect::Optional {
                    // Rule 611.2b: over once the Equipment isn't attached to it.
                    effect: Box::new(Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::permanent()
                                .has_attached(ObjectFilter::attached_self()),
                        },
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::Triggering,
                            of: Objects::Target(0),
                            except: CopyExceptions::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        }),
                    }),
                },
            )
            .with_text("Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains attached to it, you may have that creature become a copy of another target creature you control."),
        )
}
