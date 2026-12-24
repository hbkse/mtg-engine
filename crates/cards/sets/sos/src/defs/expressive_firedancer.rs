use crate::helpers::*;
use crate::ids::EXPRESSIVE_FIREDANCER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Expressive Firedancer: Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, this creature also gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXPRESSIVE_FIREDANCER, "Expressive Firedancer", "{1}{R}", &["Human", "Sorcerer"], 2, 2)
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::when(
                        five_or_more_mana_spent(Objects::Triggering),
                        Effect::gain_keyword(Objects::This, DoubleStrike),
                    ),
                ]),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, this creature also gains double strike until end of turn."),
        )
}
