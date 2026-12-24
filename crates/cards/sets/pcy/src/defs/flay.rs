use crate::helpers::*;
use crate::ids::FLAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Flay: Target player discards a card at random. Then that player discards another card at random unless they pay {1}.
pub fn card() -> CardDefinition {
    let random = || Effect::DiscardAtRandom {
        player: PlayerRef::Target(0),
        count: Amount::Fixed(1),
    };
    CardDefinition::sorcery(FLAY, "Flay", "{3}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            random(),
            // Rule 118.12: asked as the spell resolves.
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(random())),
            },
        ]),
    )
}
