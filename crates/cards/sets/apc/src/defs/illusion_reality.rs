use crate::ids::ILLUSION_REALITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Illusion // Reality
// Illusion ({U}, Instant): Target spell or permanent becomes the color of your choice until end of turn.
// Reality ({2}{G}, Instant): Destroy target artifact.
pub fn card() -> CardDefinition {
    let id = ILLUSION_REALITY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Illusion", "{U}").spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::Object(ObjectFilter::permanent()),
            ]))],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the color chosen is fixed into the
                // effect as it's created.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_color: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        ),
        CardDefinition::instant(id, "Reality", "{2}{G}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
