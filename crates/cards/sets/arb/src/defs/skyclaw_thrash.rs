use crate::ids::SKYCLAW_THRASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skyclaw Thrash: Whenever this creature attacks, flip a coin. If you win the flip, this creature gets +1/+1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYCLAW_THRASH, "Skyclaw Thrash", "{3}{U}{R}", &["Lizard", "Warrior"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_attacks(Effect::flip_coin(
                Some(Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                ])),
                None,
            ))
            .with_text("Whenever this creature attacks, flip a coin. If you win the flip, this creature gets +1/+1 and gains flying until end of turn."),
        )
}
