use crate::ids::ASHNODS_BATTLE_GEAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashnod's Battle Gear: You may choose not to untap this artifact during your untap step.
// {2}, {T}: Target creature you control gets +2/-2 for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASHNODS_BATTLE_GEAR, "Ashnod's Battle Gear", "{2}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap()), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                // Rule 611.2b.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    },
                    effect: Box::new(Effect::pump(0, 2, -2)),
                },
            )
            .with_text("{2}, {T}: Target creature you control gets +2/-2 for as long as this artifact remains tapped."),
        )
}
