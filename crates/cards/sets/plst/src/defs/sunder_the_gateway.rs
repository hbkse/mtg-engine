use crate::ids::SUNDER_THE_GATEWAY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunder the Gateway: Choose one —
// • Destroy target nontoken artifact or enchantment an opponent controls. Incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// • Incubate 2, then transform an Incubator token you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUNDER_THE_GATEWAY, "Sunder the Gateway", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .token(false)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::incubate(Amount::Fixed(2)),
            ]),
        ),
        (
            vec![],
            // The Incubator is chosen as the spell resolves, the new one
            // included (ruling).
            Effect::seq(vec![
                Effect::incubate(Amount::Fixed(2)),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .subtype("Incubator")
                        .token(true)
                        .you_control(),
                    1,
                )
                .named("chosen"),
                Effect::Transform(Objects::named("chosen")),
            ]),
        ),
    ])
}
