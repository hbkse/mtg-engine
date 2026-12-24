use crate::ids::MIND_GAMES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Games: Buyback {2}{U} (You may pay an additional {2}{U} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Tap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIND_GAMES, "Mind Games", "{U}")
        .with_ability(Ability::buyback("{2}{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Land,
            ]))],
            Effect::Tap(Objects::Target(0)),
        )
}
