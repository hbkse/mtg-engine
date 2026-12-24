use crate::helpers::*;
use crate::ids::REDOUBLED_STORMSINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Redoubled Stormsinger: First strike
// Whenever this creature attacks, for each creature token you control that entered this turn, create a tapped and attacking token that's a copy of that token. At the beginning of the next end step, sacrifice those tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REDOUBLED_STORMSINGER, "Redoubled Stormsinger", "{2}{R}", &["Orc", "Wizard"], 3, 3)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokenCopies { attached_to: None,
                        of: Objects::Matching(
                            creatures_you_control().token(true).entered_zone_this_turn(),
                        ),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
                    }
                    .named("created"),
                    // Rule 508.4: they enter attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("Whenever this creature attacks, for each creature token you control that entered this turn, create a tapped and attacking token that's a copy of that token. At the beginning of the next end step, sacrifice those tokens."),
        )
}
