use crate::helpers::*;
use crate::ids::GRAND_ARCHITECT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaRestriction, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Grand Architect: Other blue creatures you control get +1/+1.
// {U}: Target artifact creature becomes blue until end of turn.
// Tap an untapped blue creature you control: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.
pub fn card() -> CardDefinition {
    let blue_creature = || creatures_you_control().color(Color::Blue);
    CardDefinition::creature(
        GRAND_ARCHITECT,
        "Grand Architect",
        "{1}{U}{U}",
        &["Vedalken", "Artificer"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: blue_creature().other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{U}: Target artifact creature becomes blue until end of turn."),
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::tap_matching(blue_creature().tapped(false), 1)],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                // "Artifacts" without a zone are permanents (109.2), not cards elsewhere.
                abilities_of: Some(artifact()),
                other_costs: false,
                equip_abilities: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
