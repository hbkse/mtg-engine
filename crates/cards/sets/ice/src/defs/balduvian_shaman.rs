use crate::ids::BALDUVIAN_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost, KeywordAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, TextWordKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balduvian Shaman: {T}: Change the text of target white enchantment you control that doesn't have cumulative upkeep by replacing all instances of one color word with another. (For example, you may change "black creatures can't attack" to "blue creatures can't attack.") That enchantment gains "Cumulative upkeep {1}." (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALDUVIAN_SHAMAN,"Balduvian Shaman","{U}",&["Human","Cleric","Shaman"],1,1)
.with_ability(
// Rules 612.2 / 611.2a: both effects last indefinitely.
Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Enchantment).color(Color::White).you_control().with_keyword_ability(KeywordAbility::CumulativeUpkeep, false))], Effect::seq(vec![Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color)), Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::GainAbility(Box::new(Ability::cumulative_upkeep("{1}"))), until_end_of_turn: false }])).with_text("{T}: Change the text of target white enchantment you control that doesn't have cumulative upkeep by replacing all instances of one color word with another. (For example, you may change \"black creatures can't attack\" to \"blue creatures can't attack.\") That enchantment gains \"Cumulative upkeep {1}.\""))
}
