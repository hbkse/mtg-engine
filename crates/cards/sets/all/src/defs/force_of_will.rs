use crate::helpers::ice_age::pitch;
use crate::ids::FORCE_OF_WILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Force of Will: You may pay 1 life and exile a blue card from your hand rather than pay this spell's mana cost.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_OF_WILL, "Force of Will", "{3}{U}{U}")
        .with_ability(pitch(Color::Blue, 1))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
