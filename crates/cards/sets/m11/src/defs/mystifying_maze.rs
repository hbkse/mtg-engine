use crate::helpers::*;
use crate::ids::MYSTIFYING_MAZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystifying Maze: {T}: Add {C}.
// {4}, {T}: Exile target attacking creature an opponent controls. At the beginning of the next end step, return it to the battlefield tapped under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::land(MYSTIFYING_MAZE, "Mystifying Maze")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().opponent_controls(),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    // "It": the target, as the card it became in exile (603.7c).
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }),
                ]),
            )
            .with_text("{4}, {T}: Exile target attacking creature an opponent controls. At the beginning of the next end step, return it to the battlefield tapped under its owner's control."),
        )
}
