use crate::helpers::*;
use crate::ids::MIRROR_STYLE_MASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Mirror-Style Master: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Whenever this creature attacks, for each attacking modified creature you control, create a tapped and attacking token that's a copy of that creature. Exile those tokens at end of combat. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRROR_STYLE_MASTER,
        "Mirror-Style Master",
        "{4}{R}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_backup(
        1,
        vec![
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        of: Objects::Matching(creatures_you_control().attacking().modified(true)),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
                        attached_to: None,
                    }
                    .named("created"),
                    // Rule 508.4: attacking, but they never attacked.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::delayed(
                        DelayedAt::EndOfCombat,
                        Effect::exile(Objects::named("created")),
                    ),
                ]),
            )
            .with_text("Whenever this creature attacks, for each attacking modified creature you control, create a tapped and attacking token that's a copy of that creature. Exile those tokens at end of combat."),
        ],
    )
}
