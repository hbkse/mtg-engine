use crate::helpers::*;
use crate::ids::WASTESCAPE_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wastescape Battlemage: Kicker {G} and/or {1}{U}
// When you cast this spell, if it was kicked with its {G} kicker, exile target artifact or enchantment an opponent controls.
// When you cast this spell, if it was kicked with its {1}{U} kicker, return target creature an opponent controls to its owner's hand.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WASTESCAPE_BATTLEMAGE, "Wastescape Battlemage", "{1}{C}", &["Eldrazi", "Wizard"], 2, 2)
        .with_ability(Ability::kicker("{G}"))
        .with_ability(Ability::kicker("{1}{U}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                Condition::KickedWith(0),
                vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("When you cast this spell, if it was kicked with its {G} kicker, exile target artifact or enchantment an opponent controls."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                Condition::KickedWith(1),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When you cast this spell, if it was kicked with its {1}{U} kicker, return target creature an opponent controls to its owner's hand."),
        )
}
