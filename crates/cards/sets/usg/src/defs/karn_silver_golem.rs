use crate::helpers::*;
use crate::ids::KARN_SILVER_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karn, Silver Golem: Whenever Karn blocks or becomes blocked, it gets -4/+4 until end of turn.
// {1}: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn.
pub fn card() -> CardDefinition {
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(KARN_SILVER_GOLEM, "Karn, Silver Golem", "{5}", &["Golem"], 4, 4).also_type(CardType::Artifact).legendary()
.with_ability(Ability::triggered(blocks_or_becomes_blocked(), vec![], Effect::pump_self(-4, 4)).with_text("Whenever Karn blocks or becomes blocked, it gets -4/+4 until end of turn."))
// Rules 613.4b / 611.2d: base power and toughness follow its mana value.
.with_ability(Ability::activated(vec![mana("{1}")], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact).not_type(CardType::Creature))], Effect::until_end_of_turn(Objects::Target(0), ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature], set_base_pt_amounts: Some((mana_value(), mana_value())), ..Default::default() }))).with_text("{1}: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn."))
}
