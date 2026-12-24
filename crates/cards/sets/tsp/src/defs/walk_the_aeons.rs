use crate::ids::WALK_THE_AEONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Walk the Aeons: Buyback—Sacrifice three Islands. (You may sacrifice three Islands in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target player takes an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WALK_THE_AEONS, "Walk the Aeons", "{4}{U}{U}")
        .with_ability(Ability::buyback_with(vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent().subtype("Island").you_control(),
            3,
            vec![],
        )]))
        .spell(
            vec![TargetSpec::player()],
            Effect::ExtraTurn {
                player: PlayerRef::Target(0),
                rules: vec![],
            },
        )
}
