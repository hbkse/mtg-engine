use crate::helpers::*;
use crate::ids::BRONZE_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bronze Guardian: Double strike
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Other artifacts you control have ward {2}.
// Bronze Guardian's power is equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRONZE_GUARDIAN,
        "Bronze Guardian",
        "{4}{W}",
        &["Golem"],
        0,
        5,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
            .other(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: Amount::Fixed(5),
        },
    ))
}
