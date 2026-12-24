use crate::helpers::*;
use crate::ids::BLINKMOTH_NEXUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Blinkmoth Nexus: {T}: Add {C}.
// {1}: This land becomes a 1/1 Blinkmoth artifact creature with flying until end of turn. It's still a land.
// {1}, {T}: Target Blinkmoth creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLINKMOTH_NEXUS, "Blinkmoth Nexus")
.with_ability(Ability::tap_for_mana(ManaType::Colorless))
.with_ability(Ability::activated(vec![mana("{1}")], vec![], Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature, CardType::Artifact], add_subtypes: strings(&["Blinkmoth"]), set_base_pt: Some((1, 1)), add_abilities: vec![Ability::Keyword(Keyword::Flying)], ..Default::default() }))).with_text("{1}: This land becomes a 1/1 Blinkmoth artifact creature with flying until end of turn. It's still a land."))
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().subtype("Blinkmoth"))], Effect::pump(0, 1, 1)).with_text("{1}, {T}: Target Blinkmoth creature gets +1/+1 until end of turn."))
}
