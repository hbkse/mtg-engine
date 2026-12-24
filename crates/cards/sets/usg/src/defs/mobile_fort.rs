use crate::helpers::*;
use crate::ids::MOBILE_FORT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mobile Fort: Defender (This creature can't attack.)
// {3}: This creature gets +3/-1 until end of turn and can attack this turn as though it didn't have defender. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOBILE_FORT, "Mobile Fort", "{4}", &["Wall"], 0, 6).also_type(CardType::Artifact)
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::activated_once_per_turn(vec![mana("{3}")], vec![], Effect::seq(vec![Effect::pump_self(3, -1), Effect::gain_ability(Objects::This, Ability::Static(StaticAbility::AttackAsThoughNoDefender { filter: ObjectFilter::attached_self() }))])).with_text("{3}: This creature gets +3/-1 until end of turn and can attack this turn as though it didn't have defender. Activate only once each turn."))
}
