use crate::helpers::*;
use crate::ids::VEDALKEN_ENGINEER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Vedalken Engineer: {T}: Add two mana of any one color. Spend this mana only to cast artifact spells or activate abilities of artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEDALKEN_ENGINEER, "Vedalken Engineer", "{1}{U}", &["Vedalken", "Artificer"], 1, 1)
.with_ability(tap_mana_ability(Effect::ProduceMana { mana: ManaProduce::Choice { options: all_colors(), count: 2 }, restriction: Some(ManaRestriction { spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)), abilities_of: Some(artifact()), ..Default::default() }), rider: None, persistent: false }).with_text("{T}: Add two mana of any one color. Spend this mana only to cast artifact spells or activate abilities of artifacts."))
}
