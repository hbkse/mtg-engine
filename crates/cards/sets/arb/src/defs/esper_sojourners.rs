use crate::ids::ESPER_SOJOURNERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Esper Sojourners: When you cycle this card and when this creature dies, you may tap or untap target permanent.
// Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESPER_SOJOURNERS, "Esper Sojourners", "{W}{U}{B}", &["Vedalken", "Wizard"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::CycleThis,
                    Trigger::dies(ObjectFilter::attached_self()),
                ]),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Optional {
                    effect: Box::new(Effect::ChoiceOf(vec![Effect::Tap(Objects::Target(0)), Effect::Untap(Objects::Target(0))])),
                },
            )
            .with_text("When you cycle this card and when this creature dies, you may tap or untap target permanent."),
        )
        .with_ability(Ability::cycling("{2}{U}"))
}
