use crate::helpers::*;
use crate::ids::ENTRANCING_LYRE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Entrancing Lyre: You may choose not to untap this artifact during your untap step.
// {X}, {T}: Tap target creature with power X or less. It doesn't untap during its controller's untap step for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ENTRANCING_LYRE, "Entrancing Lyre", "{3}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{X}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().max_power_amount(Amount::X),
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
            .with_text("{X}, {T}: Tap target creature with power X or less. It doesn't untap during its controller's untap step for as long as this artifact remains tapped."),
        )
}
