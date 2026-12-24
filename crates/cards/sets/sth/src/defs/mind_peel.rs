use crate::helpers::*;
use crate::ids::MIND_PEEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Mind Peel: Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_PEEL, "Mind Peel", "{B}")
        .with_ability(Ability::buyback("{2}{B}{B}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(1)),
            },
        )
}
