use crate::ids::MOLE_WORMS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mole Worms: You may choose not to untap this creature during your untap step.
// {T}: Tap target land. It doesn't untap during its controller's untap step for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLE_WORMS, "Mole Worms", "{2}{B}", &["Worm"], 1, 1)
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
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
            .with_text("{T}: Tap target land. It doesn't untap during its controller's untap step for as long as this creature remains tapped."),
        )
}
