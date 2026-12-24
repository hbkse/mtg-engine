use crate::helpers::*;
use crate::ids::NOGI_DRACO_ZEALOT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Nogi, Draco-Zealot: Dragon spells you cast cost {1} less to cast.
// Whenever Nogi attacks, if you control three or more Dragons, until end of turn, Nogi becomes a Dragon with base power and toughness 5/5 and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOGI_DRACO_ZEALOT,
        "Nogi, Draco-Zealot",
        "{1}{R}{R}",
        &["Kobold", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Dragon"),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(ObjectFilter::permanent().subtype("Dragon"), 3),
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    // Rule 205.1a: it's a Dragon and no other creature type.
                    lose_all_creature_types: true,
                    add_subtypes: strings(&["Dragon"]),
                    set_base_pt: Some((5, 5)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever Nogi attacks, if you control three or more Dragons, until end of turn, Nogi becomes a Dragon with base power and toughness 5/5 and gains flying."),
    )
}
