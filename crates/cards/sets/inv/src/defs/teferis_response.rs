use crate::ids::TEFERIS_RESPONSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Teferi's Response: Counter target spell or ability an opponent controls that targets a land you control. If a permanent's ability is countered this way, destroy that permanent.
// Draw two cards.
pub fn card() -> CardDefinition {
    let your_land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::instant(TEFERIS_RESPONSE, "Teferi's Response", "{1}{U}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(
                ObjectFilter::spell()
                    .controlled_by(ControllerFilter::Opponent)
                    .targeting(your_land()),
            ),
            TargetFilter::stack_ability(ControllerFilter::Opponent)
                .that_targets(Some(your_land()), None),
        ]))],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::Destroy(Objects::CounteredAbilitySources),
            Effect::draw(2),
        ]),
    )
}
