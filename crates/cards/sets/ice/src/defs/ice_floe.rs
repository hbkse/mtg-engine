use crate::ids::ICE_FLOE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ice Floe: You may choose not to untap this land during your untap step.
// {T}: Tap target creature without flying that's attacking you. It doesn't untap during its controller's untap step for as long as this land remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(ICE_FLOE, "Ice Floe")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .without_keyword(Keyword::Flying)
                        .attacking_player(ControllerFilter::You),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rule 611.2b.
                    Effect::doesnt_untap_for_as_long_as(
                        Objects::Target(0),
                        Objects::This,
                        ObjectFilter::permanent().tapped(true),
                    ),
                ]),
            )
            .with_text("{T}: Tap target creature without flying that's attacking you. It doesn't untap during its controller's untap step for as long as this land remains tapped."),
        )
}
