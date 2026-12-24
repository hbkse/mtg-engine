use crate::helpers::*;
use crate::ids::PRICE_OF_PROGRESS;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Price of Progress: Price of Progress deals damage to each player equal to twice the number of nonbasic lands that player controls.
pub fn card() -> CardDefinition {
    let nonbasic = |whose| {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .controlled_by(whose),
            )),
            2,
        )
    };
    CardDefinition::instant(PRICE_OF_PROGRESS, "Price of Progress", "{1}{R}")
        // Rule 120.4: one damage event, dealt to both at the same time.
        .spell(
            vec![],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Players(PlayerRef::Controller),
                        nonbasic(ControllerFilter::You),
                    ),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        nonbasic(ControllerFilter::Opponent),
                    ),
                ],
            ),
        )
}
