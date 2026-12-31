use crate::helpers::*;
use crate::ids::BOLDWYR_INTIMIDATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Boldwyr Intimidator: Cowards can't block Warriors.
// {R}: Target creature becomes a Coward until end of turn.
// {2}{R}: Target creature becomes a Warrior until end of turn.
pub fn card() -> CardDefinition {
    // Rules 205.1a / 305.7: the creature types are replaced.
    let becomes = |subtype: &str| {
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_subtypes: Some(strings(&[subtype])),
                ..Default::default()
            }),
        )
    };
    CardDefinition::creature(
        BOLDWYR_INTIMIDATOR,
        "Boldwyr Intimidator",
        "{5}{R}{R}",
        &["Giant", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().subtype("Coward"),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::permanent().subtype("Warrior")),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            becomes("Coward"),
        )
        .with_text("{R}: Target creature becomes a Coward until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::creature()],
            becomes("Warrior"),
        )
        .with_text("{2}{R}: Target creature becomes a Warrior until end of turn."),
    )
}
