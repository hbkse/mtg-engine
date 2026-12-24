use crate::helpers::*;
use crate::ids::AUTUMN_WILLOW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Autumn Willow: Shroud (This creature can't be the target of spells or abilities.)
// {G}: Until end of turn, Autumn Willow can be the target of spells and abilities controlled by target player as though it didn't have shroud.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUTUMN_WILLOW,"Autumn Willow","{4}{G}{G}",&["Avatar"],4,4).legendary()
.with_keywords(&[Keyword::Shroud])
.with_ability(Ability::activated(vec![mana("{G}")], vec![TargetSpec::player()], Effect::GrantPlayerAbilities { player: PlayerRef::Target(0), abilities: vec![Ability::Static(StaticAbility::TargetAsThoughNoShroud { objects: ObjectFilter::them() })], about: Some(Objects::This) }).with_text("{G}: Until end of turn, Autumn Willow can be the target of spells and abilities controlled by target player as though it didn't have shroud."))
}
