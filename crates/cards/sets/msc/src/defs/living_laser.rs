use crate::helpers::*;
use crate::ids::LIVING_LASER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Living Laser: Haste
// Whenever Living Laser attacks, for each card you've discarded this turn, create a token that's a copy of Living Laser, except the token isn't legendary. The tokens enter tapped and attacking. Exile the tokens at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVING_LASER, "Living Laser", "{4}{R}", &["Elemental", "Villain"], 4, 4)
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            // Rules 110.5b, 508.4: tapped and attacking, never declared.
            Effect::CreateTokenCopies {
                of: Objects::This,
                count: Amount::cards_discarded_this_turn(),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
                tapped: true,
                attached_to: None,
            }
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
            at_next_end_step(Effect::exile(Objects::named("created"))),
        ]))
        .with_text("Whenever Living Laser attacks, for each card you've discarded this turn, create a token that's a copy of Living Laser, except the token isn't legendary. The tokens enter tapped and attacking. Exile the tokens at the beginning of the next end step."),
    )
}
