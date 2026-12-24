use crate::helpers::*;
use crate::ids::FABRICATION_FOUNDRY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec, Together};

// Fabrication Foundry: {T}: Add {W}. Spend this mana only to cast an artifact spell or activate an ability of an artifact source.
// {2}{W}, {T}, Exile one or more other artifacts you control with total mana value X: Return target artifact card with mana value X or less from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // Rules 107.3a / 602.2b: X is announced as it's activated; the exiled
    // artifacts add up to exactly X (202.3) and the target reads the same X.
    let mut together = vec![Together::AtLeast(Amount::Fixed(1))];
    together.extend(Together::total_mana_value(Amount::X));
    CardDefinition::artifact(FABRICATION_FOUNDRY, "Fabrication Foundry", "{1}{W}")
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::White]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![
                        mana("{2}{W}"),
                        Cost::Tap,
                        Cost::ExileAnyNumber {
                            filter: ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .you_control()
                                .other(),
                            together,
                        },
                    ],
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .max_mana_value_amount(Amount::X),
                    )],
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                )
            })
            .with_text("{2}{W}, {T}, Exile one or more other artifacts you control with total mana value X: Return target artifact card with mana value X or less from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
