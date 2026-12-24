use crate::helpers::*;
use crate::ids::ALEXIOS_DEIMOS_OF_KOSMOS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Alexios, Deimos of Kosmos: Trample
// Alexios attacks each combat if able, can't be sacrificed, and can't attack its owner.
// At the beginning of each player's upkeep, that player gains control of Alexios, untaps it, and puts a +1/+1 counter on it. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    let restricted = |restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        })
    };
    CardDefinition::creature(
        ALEXIOS_DEIMOS_OF_KOSMOS,
        "Alexios, Deimos of Kosmos",
        "{3}{R}",
        &["Human", "Berserker"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(restricted(Restriction::AttacksEachCombatIfAble))
    .with_ability(restricted(Restriction::CantBeSacrificed))
    // Rule 508.1c: the player only; "you" here is the player attacked. Their
    // planeswalkers can be attacked (ruling).
    .with_ability(restricted(Restriction::CantAttackPlayerUnless(
        Condition::Not(Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::in_zone(FilterZone::Any).you_own(),
        })),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Triggering,
                    until_end_of_turn: false,
                },
                Effect::Untap(Objects::This),
                plus_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("At the beginning of each player's upkeep, that player gains control of Alexios, untaps it, and puts a +1/+1 counter on it. It gains haste until end of turn."),
    )
}
