use crate::helpers::*;
use crate::ids::YORE_TILLER_NEPHILIM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Yore-Tiller Nephilim: Whenever this creature attacks, return target creature card from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YORE_TILLER_NEPHILIM,
        "Yore-Tiller Nephilim",
        "{W}{U}{B}{R}",
        &["Nephilim"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                // Rule 508.4: it never "attacked".
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("Whenever this creature attacks, return target creature card from your graveyard to the battlefield tapped and attacking."),
    )
}
