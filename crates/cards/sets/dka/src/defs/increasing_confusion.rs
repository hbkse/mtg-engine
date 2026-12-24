use crate::ids::INCREASING_CONFUSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Increasing Confusion: Target player mills X cards. If this spell was cast from a graveyard, that player mills twice that many cards instead.
// Flashback {X}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCREASING_CONFUSION, "Increasing Confusion", "{X}{U}")
        .with_ability(Ability::flashback("{X}{U}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::IfElse {
                    condition: Box::new(Condition::CastFromGraveyard),
                    then: Box::new(Amount::Scaled(Box::new(Amount::X), 2)),
                    otherwise: Box::new(Amount::X),
                },
            },
        )
}
