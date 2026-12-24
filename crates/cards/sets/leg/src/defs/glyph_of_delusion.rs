use crate::helpers::*;
use crate::ids::GLYPH_OF_DELUSION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Glyph of Delusion: Put X glyph counters on target creature that target Wall blocked this turn, where X is the power of that blocked creature. The creature gains "This creature doesn't untap during your untap step if it has a glyph counter on it" and "At the beginning of your upkeep, remove a glyph counter from this creature."
pub fn card() -> CardDefinition {
    let glyph = || named("glyph");
    let gains = |ability| Effect::Continuous {
        what: Objects::Target(0),
        kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    CardDefinition::instant(GLYPH_OF_DELUSION, "Glyph of Delusion", "{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().with(Predicate::BlockedByThisTurn(
                Box::new(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(1))),
            ))),
            TargetSpec::object(ObjectFilter::creature().subtype("Wall")),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: glyph(),
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
            gains(Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::attached_self().with_counter(glyph()),
                restriction: Restriction::DoesntUntap,
            })),
            gains(
                Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: glyph(),
                        count: Amount::Fixed(1),
                    },
                )
                .with_text(
                    "At the beginning of your upkeep, remove a glyph counter from this creature.",
                ),
            ),
        ]),
    )
}
