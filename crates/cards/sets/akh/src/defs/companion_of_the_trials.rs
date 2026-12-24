use crate::helpers::*;
use crate::ids::COMPANION_OF_THE_TRIALS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Companion of the Trials: Flying
// {1}{W}: Untap target creature. Activate only if you control a Gideon planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMPANION_OF_THE_TRIALS,
        "Companion of the Trials",
        "{2}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(control_at_least(planeswalker().subtype("Gideon"), 1)),
            ..ActivatedAbility::new(
                vec![mana("{1}{W}")],
                vec![TargetSpec::creature()],
                Effect::Untap(Objects::Target(0)),
            )
        })
        .with_text(
            "{1}{W}: Untap target creature. Activate only if you control a Gideon planeswalker.",
        ),
    )
}
