use crate::helpers::ice_age::pitch_on_others_turns;
use crate::helpers::*;
use crate::ids::FORCE_OF_VIGOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Force of Vigor: If it's not your turn, you may exile a green card from your hand rather than pay this spell's mana cost.
// Destroy up to two target artifacts and/or enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_OF_VIGOR, "Force of Vigor", "{2}{G}{G}")
        .with_ability(pitch_on_others_turns(Color::Green))
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment()).up_to(Amount::Fixed(2))],
            Effect::Destroy(Objects::EachTarget),
        )
}
