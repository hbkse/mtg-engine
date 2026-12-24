use crate::ids::BALDUVIAN_WARLORD;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Balduvian Warlord: {T}: Remove target blocking creature from combat. Creatures it was blocking that hadn't become blocked by another creature this combat become unblocked, then it blocks an attacking creature of your choice. Activate only during the declare blockers step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_WARLORD,
        "Balduvian Warlord",
        "{3}{R}",
        &["Human", "Barbarian"],
        3,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 602.5b; any player's declare blockers step (ruling).
            condition: Some(Condition::DuringStep(Step::DeclareBlockers)),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().is_blocking(),
                )],
                // Rules 506.4 / 509.1h.
                Effect::seq(vec![
                    Effect::RemoveFromCombatAndUnblock(Objects::Target(0)),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::creature().attacking(),
                        1,
                    ).named("chosen"),
                    Effect::BlockCreature {
                        blocker: Objects::Target(0),
                        attacker: Objects::named("chosen"),
                    },
                ]),
            )
        })
        .with_text("{T}: Remove target blocking creature from combat. Creatures it was blocking that hadn't become blocked by another creature this combat become unblocked, then it blocks an attacking creature of your choice. Activate only during the declare blockers step."),
    )
}
