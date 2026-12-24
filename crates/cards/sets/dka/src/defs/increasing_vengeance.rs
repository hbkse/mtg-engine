use crate::helpers::*;
use crate::ids::INCREASING_VENGEANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Increasing Vengeance: Copy target instant or sorcery spell you control. If this spell was cast from a graveyard, copy that spell twice instead. You may choose new targets for the copies.
// Flashback {3}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(INCREASING_VENGEANCE, "Increasing Vengeance", "{R}{R}")
        .with_ability(Ability::flashback("{3}{R}{R}"))
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
            Effect::copy_spell(0).times(Amount::IfElse {
                condition: Box::new(Condition::CastFromGraveyard),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(1)),
            }),
        )
}
