use crate::helpers::*;
use crate::ids::LAND_EQUILIBRIUM;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Land Equilibrium: If an opponent who controls at least as many lands as you do would put a land onto the battlefield, that player instead puts that land onto the battlefield then sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(LAND_EQUILIBRIUM, "Land Equilibrium", "{2}{U}{U}").with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(lands().you_control())),
                    Box::new(count(lands().opponent_controls())),
                ),
                n: 1,
            })),
            StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .put_onto_battlefield_by(ControllerFilter::Opponent),
                },
                instead: Instead::EventThenEffect(Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                })),
            },
        ),
    )
}
