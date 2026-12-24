use crate::helpers::*;
use crate::ids::SOUL_SCULPTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Sculptor: {1}{W}, {T}: Target creature becomes an enchantment and loses all abilities until a player casts a creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOUL_SCULPTOR, "Soul Sculptor", "{2}{W}", &["Human"], 1, 1)
// Rule 205.1a: an enchantment and nothing else.
.with_ability(Ability::activated(vec![mana("{1}{W}"), Cost::Tap], vec![TargetSpec::creature()], Effect::ForAsLongAs { condition: ForAsLongAs::UntilAPlayerCasts(ObjectFilter::spell().with_type(CardType::Creature)), effect: Box::new(Effect::until_end_of_turn(Objects::Target(0), ContinuousEffectKind::Characteristics(CharacteristicChanges { set_types: Some(vec![CardType::Enchantment]), lose_all_creature_types: true, lose_all_abilities: true, ..Default::default() }))) }).with_text("{1}{W}, {T}: Target creature becomes an enchantment and loses all abilities until a player casts a creature spell."))
}
