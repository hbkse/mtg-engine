use crate::helpers::*;
use crate::ids::INDORAPTOR_THE_PERFECT_HYBRID;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Indoraptor, the Perfect Hybrid: Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is the damage dealt to your opponents this turn.)
// Menace
// Enrage — Whenever Indoraptor is dealt damage, choose an opponent at random. Indoraptor deals damage equal to its power to that player unless they sacrifice a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDORAPTOR_THE_PERFECT_HYBRID,
        "Indoraptor, the Perfect Hybrid",
        "{1}{B/G}{R}",
        &["Dinosaur", "Mutant"],
        3,
        1,
    )
    .legendary()
    .with_ability(Ability::bloodthirst_x())
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            // Two players: the opponent chosen at random is the one there is.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature()
                            .token(false)
                            .controlled_by(ControllerFilter::ThatPlayer),
                    },
                    then: None,
                    // Rule 608.2h: its power as it last existed, if it's gone.
                    otherwise: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    })),
                }),
            },
        )
        .with_text("Enrage — Whenever Indoraptor is dealt damage, choose an opponent at random. Indoraptor deals damage equal to its power to that player unless they sacrifice a nontoken creature of their choice."),
    )
}
