use crate::ids::RAY_OF_FROST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ray of Frost: Flash
// Enchant creature
// When this Aura enters, if enchanted creature is red, tap it.
// As long as enchanted creature is red, it loses all abilities.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    let red = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().color(Color::Red),
    };
    CardDefinition::aura(
        RAY_OF_FROST,
        "Ray of Frost",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            red(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, if enchanted creature is red, tap it."),
    )
    .with_ability(Ability::as_long_as(
        red(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        },
    ))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
