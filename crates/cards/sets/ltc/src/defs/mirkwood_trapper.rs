use crate::helpers::*;
use crate::ids::MIRKWOOD_TRAPPER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Mirkwood Trapper: Whenever a player attacks you, target attacking creature gets -2/-0 until end of turn.
// Whenever a player attacks, if they aren't attacking you, that player chooses an attacking creature. It gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRKWOOD_TRAPPER,
        "Mirkwood Trapper",
        "{1}{G}{U}",
        &["Elf", "Scout"],
        1,
        4,
    )
    .with_ability(
        // Rule 508.3b.
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::Any,
                defender: Who::You,
            },
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, -2, 0),
        )
        .with_text("Whenever a player attacks you, target attacking creature gets -2/-0 until end of turn."),
    )
    .with_ability(
        // Attacking only a planeswalker you control or a battle you protect
        // isn't attacking you (rule 508.1b); your own attacks count too.
        Ability::triggered_if(
            Trigger::attack(Who::Any, 1),
            Condition::Not(Box::new(one_exists(
                ObjectFilter::creature().attacking_player(ControllerFilter::You),
            ))),
            vec![],
            Effect::seq(vec![
                // Only the active player attacks (rule 508.1).
                Effect::choose_objects(
                    PlayerRef::ActivePlayer,
                    ObjectFilter::creature().attacking(),
                    1,
                )
                .named("chosen"),
                Effect::pump(Objects::named("chosen"), 2, 0),
            ]),
        )
        .with_text("Whenever a player attacks, if they aren't attacking you, that player chooses an attacking creature. It gets +2/+0 until end of turn."),
    )
}
