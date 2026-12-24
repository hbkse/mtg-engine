use crate::helpers::*;
use crate::ids::RUST_TICK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rust Tick: You may choose not to untap this creature during your untap step.
// {1}, {T}: Tap target artifact. It doesn't untap during its controller's untap step for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_TICK, "Rust Tick", "{3}", &["Insect"], 1, 3)
        .also_type(CardType::Artifact)
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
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
            .with_text("{1}, {T}: Tap target artifact. It doesn't untap during its controller's untap step for as long as this creature remains tapped."),
        )
}
