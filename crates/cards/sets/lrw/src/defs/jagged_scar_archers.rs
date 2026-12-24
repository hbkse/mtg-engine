use crate::helpers::*;
use crate::ids::JAGGED_SCAR_ARCHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jagged-Scar Archers: Jagged-Scar Archers's power and toughness are each equal to the number of Elves you control.
// {T}: This creature deals damage equal to its power to target creature with flying.
pub fn card() -> CardDefinition {
    let elves = || count(ObjectFilter::permanent().subtype("Elf").you_control());
    CardDefinition::creature(
        JAGGED_SCAR_ARCHERS,
        "Jagged-Scar Archers",
        "{1}{G}{G}",
        &["Elf", "Archer"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: elves(),
            toughness: elves(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Keyword(Keyword::Flying)),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text(
            "{T}: This creature deals damage equal to its power to target creature with flying.",
        ),
    )
}
