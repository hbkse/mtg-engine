use crate::helpers::*;
use crate::ids::AJANI_GOLDMANE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ajani Goldmane: +1: You gain 2 life.
// −1: Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.
// −6: Create a white Avatar creature token. It has "This token's power and toughness are each equal to your life total."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(AJANI_GOLDMANE, "Ajani Goldmane", "{2}{W}{W}", "Ajani", 4)
        .legendary()
        .with_ability(Ability::loyalty(1, vec![], Effect::gain_life(2)).with_text("+1: You gain 2 life."))
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Vigilance,
                    ),
                ]),
            )
            .with_text("−1: Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::create_tokens(token("m10", token_ids::AVATAR_X_X_WHITE), 1),
            )
            .with_text("−6: Create a white Avatar creature token. It has \"This token's power and toughness are each equal to your life total.\""),
        )
}
