use crate::ids::XENIC_POLTERGEIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, ForAsLongAs, Objects, Quantity,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Xenic Poltergeist: {T}: Until your next upkeep, target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value.
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.2d: base power and toughness computed for the
    // artifact it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(
        XENIC_POLTERGEIST,
        "Xenic Poltergeist",
        "{1}{B}{B}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .not_type(Creature),
            )],
            // Rule 611.2a: "until your next upkeep".
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilYourNextUpkeep,
                effect: Box::new(Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![Creature],
                        set_base_pt_amounts: Some((mana_value(), mana_value())),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("{T}: Until your next upkeep, target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value."),
    )
}
