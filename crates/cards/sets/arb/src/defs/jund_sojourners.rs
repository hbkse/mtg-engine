use crate::ids::JUND_SOJOURNERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jund Sojourners: When you cycle this card and when this creature dies, you may have it deal 1 damage to any target.
// Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUND_SOJOURNERS, "Jund Sojourners", "{B}{R}{G}", &["Lizard", "Shaman"], 3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::CycleThis,
                    Trigger::dies(ObjectFilter::attached_self()),
                ]),
                vec![TargetSpec::any_target()],
                Effect::Optional {
                    effect: Box::new(Effect::damage(1, 0)),
                },
            )
            .with_text("When you cycle this card and when this creature dies, you may have it deal 1 damage to any target."),
        )
        .with_ability(Ability::cycling("{2}{R}"))
}
