use crate::helpers::*;
use crate::ids::DESERTERS_QUARTERS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deserter's Quarters: You may choose not to untap this artifact during your untap step.
// {6}, {T}: Tap target creature. It doesn't untap during its controller's untap step for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DESERTERS_QUARTERS, "Deserter's Quarters", "{2}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap],
                vec![TargetSpec::creature()],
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
            .with_text("{6}, {T}: Tap target creature. It doesn't untap during its controller's untap step for as long as this artifact remains tapped."),
        )
}
