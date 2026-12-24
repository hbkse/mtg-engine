use crate::helpers::*;
use crate::ids::SUN_BLESSED_GUARDIAN_FURNACE_BLESSED_CONQUEROR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;

// Sun-Blessed Guardian: {5}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either {R} or 2 life.)
// // Furnace-Blessed Conqueror: Whenever this creature attacks, create a tapped and attacking token that's a copy of it. Put a +1/+1 counter on that token for each +1/+1 counter on this creature. Sacrifice that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_BLESSED_GUARDIAN_FURNACE_BLESSED_CONQUEROR,
        "Sun-Blessed Guardian",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(transform_ability(
        "{5}{R/P}",
        "{5}{R/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            SUN_BLESSED_GUARDIAN_FURNACE_BLESSED_CONQUEROR,
            "Furnace-Blessed Conqueror",
            "",
            &["Phyrexian", "Cleric"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Red, Color::White])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::This,
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
}.named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::PutCounters {
                        on: Objects::named("created"),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                        },
                    },
                    Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever this creature attacks, create a tapped and attacking token that's a copy of it. Put a +1/+1 counter on that token for each +1/+1 counter on this creature. Sacrifice that token at the beginning of the next end step."),
        ),
    )
}
