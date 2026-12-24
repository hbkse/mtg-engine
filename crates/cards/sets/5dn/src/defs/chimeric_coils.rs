use crate::helpers::*;
use crate::ids::CHIMERIC_COILS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;

// Chimeric Coils: {X}{1}: This artifact becomes an X/X Construct artifact creature. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_COILS, "Chimeric Coils", "{1}")
.with_ability(Ability::activated(vec![mana("{X}{1}")], vec![], Effect::seq(vec![
    Effect::Continuous { what: Objects::This, kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Artifact, CardType::Creature], set_subtypes: Some(strings(&["Construct"])), ..Default::default() }), until_end_of_turn: false },
    Effect::set_base_power_toughness(Objects::This, Amount::X, Amount::X, false),
    at_next_end_step(Effect::sacrifice(Objects::This)),
])).with_text("{X}{1}: This artifact becomes an X/X Construct artifact creature. Sacrifice it at the beginning of the next end step."))
}
