use crate::ids::ORACLES_RESTORATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Oracle's Restoration: Target creature you control gets +1/+1 until end of turn. You draw a card and gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ORACLES_RESTORATION, "Oracle's Restoration", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::draw(1),
            Effect::gain_life(1),
        ]),
    )
}
