use crate::ids::SAND_SQUID;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sand Squid: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// You may choose not to untap this creature during your untap step.
// {T}: Tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAND_SQUID, "Sand Squid", "{3}{U}", &["Squid", "Beast"], 2, 2)
        .with_keywords(&[Keyword::Islandwalk])
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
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
            .with_text("{T}: Tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped."),
        )
}
