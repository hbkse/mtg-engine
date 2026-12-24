use crate::ids::TAWNOSS_WEAPONRY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tawnos's Weaponry: You may choose not to untap this artifact during your untap step.
// {2}, {T}: Target creature gets +1/+1 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAWNOSS_WEAPONRY, "Tawnos's Weaponry", "{2}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap()), Cost::Tap],
                vec![TargetSpec::creature()],
                // Rule 611.2b.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 1, 1)),
                },
            )
            .with_text(
                "{2}, {T}: Target creature gets +1/+1 for as long as this artifact remains tapped.",
            ),
        )
}
