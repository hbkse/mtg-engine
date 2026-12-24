use crate::helpers::*;
use crate::ids::WHIPPOORWILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Whippoorwill: {G}{G}, {T}: Target creature can't be regenerated this turn. Damage that would be dealt to that creature this turn can't be prevented or dealt instead to another permanent or player. When the creature dies this turn, exile the creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIPPOORWILL, "Whippoorwill", "{G}", &["Bird"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{G}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
                Effect::rule_about(Objects::Target(0), |it| {
                    StaticAbility::DamageCantBePrevented {
                        from: None,
                        to: Some(it),
                        combat_only: false,
                        or_redirected: true,
                    }
                }),
                // Rule 603.7b: a delayed trigger that lasts this turn.
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::exile(Objects::Target(0)),
                )
                .this_turn(),
            ]),
        )
        .with_text("{G}{G}, {T}: Target creature can't be regenerated this turn. Damage that would be dealt to that creature this turn can't be prevented or dealt instead to another permanent or player. When the creature dies this turn, exile the creature."),
    )
}
