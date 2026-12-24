use crate::ids::VEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Vex: Counter target spell. That spell's controller may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VEX, "Vex", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::performed_by(
                PlayerRef::ControllerOfTarget(0),
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            ),
        ]),
    )
}
