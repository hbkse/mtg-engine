use crate::helpers::*;
use crate::ids::NUMOT_THE_DEVASTATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Numot, the Devastator: Flying
// Whenever Numot deals combat damage to a player, you may pay {2}{R}. If you do, destroy up to two target lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NUMOT_THE_DEVASTATOR,
        "Numot, the Devastator",
        "{3}{U}{R}{W}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // The targets are chosen as it triggers; the payment is on resolution.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                .up_to(Amount::Fixed(2))],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Destroy(Objects::EachTarget))),
                otherwise: None,
            },
        )
        .with_text("Whenever Numot deals combat damage to a player, you may pay {2}{R}. If you do, destroy up to two target lands."),
    )
}
