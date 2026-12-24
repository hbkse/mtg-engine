use crate::helpers::*;
use crate::ids::DELUGE_VIRTUOSO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deluge Virtuoso: When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, this creature gets +2/+2 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DELUGE_VIRTUOSO, "Deluge Virtuoso", "{2}{U}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                tap_and_stun_counters(Objects::Target(0), Amount::Fixed(1)),
            )
            .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
        )
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::if_else(
                    five_or_more_mana_spent(Objects::Triggering),
                    Effect::pump_self(2, 2),
                    Effect::pump_self(1, 1),
                ),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, this creature gets +2/+2 until end of turn instead."),
        )
}
