use crate::helpers::*;
use crate::ids::THE_SEEDCORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Seedcore: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast Phyrexian creature spells.
// Corrupted — {T}: Target 1/1 creature gets +2/+1 until end of turn. Activate only if an opponent has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_SEEDCORE, "The Seedcore")
        .with_subtypes(&["Sphere"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .subtype("Phyrexian"),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().min_power(1).max_power(1).min_toughness(1).max_toughness(1),
                )],
                Effect::pump(0, 2, 1),
                false,
                false,
                Some(corrupted()),
            )
            .with_text("Corrupted — {T}: Target 1/1 creature gets +2/+1 until end of turn. Activate only if an opponent has three or more poison counters."),
        )
}
