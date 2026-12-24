use crate::helpers::*;
use crate::ids::ARCHAICS_AGONY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Archaic's Agony: Converge — Archaic's Agony deals X damage to target creature, where X is the number of colors of mana spent to cast this spell. Exile cards from the top of your library equal to the excess damage dealt to that creature this way. You may play those cards until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARCHAICS_AGONY, "Archaic's Agony", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: colors_spent(),
            }
            .named("damaged"),
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::excess_named("damaged")),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
