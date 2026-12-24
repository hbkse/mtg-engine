use crate::helpers::*;
use crate::ids::WALKING_WALL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Walking Wall: Defender
// {3}: This creature gets +3/-1 until end of turn and can attack this turn as though it didn't have defender. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALKING_WALL,"Walking Wall","{4}",&["Wall"],0,6).also_type(CardType::Artifact)
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::activated_once_per_turn(vec![mana("{3}")], vec![], Effect::seq(vec![Effect::pump_self(3, -1), Effect::rule_about(Objects::This, |it| StaticAbility::AttackAsThoughNoDefender { filter: it })])).with_text("{3}: This creature gets +3/-1 until end of turn and can attack this turn as though it didn't have defender. Activate only once each turn."))
}
