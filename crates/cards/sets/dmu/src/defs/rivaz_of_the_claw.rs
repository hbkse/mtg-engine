use crate::helpers::*;
use crate::ids::RIVAZ_OF_THE_CLAW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rivaz of the Claw: Menace
// {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon creature spells.
// Once during each of your turns, you may cast a Dragon creature spell from your graveyard.
// Whenever you cast a Dragon creature spell from your graveyard, it gains "When this creature dies, exile it."
pub fn card() -> CardDefinition {
    let dragon_creature_spell = || {
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .subtype("Dragon")
    };
    CardDefinition::creature(
        RIVAZ_OF_THE_CLAW,
        "Rivaz of the Claw",
        "{1}{B}{R}",
        &["Lizard", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::AnyCombination {
            count: Amount::Fixed(2),
            options: all_colors(),
            colors_of: None,
        },
        restriction: Some(ManaRestriction {
            spells: Some(dragon_creature_spell()),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .subtype("Dragon"),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        // What it gains stays with the permanent it becomes (400.7a), with no
        // duration (611.2a: it lasts as long as that permanent).
        Ability::triggered(
            Trigger::casts(
                Who::You,
                dragon_creature_spell().cast_from(FilterZone::Graveyard).you_own(),
            ),
            vec![],
            Effect::Continuous {
                what: Objects::Triggering,
                kind: ContinuousEffectKind::GainAbility(Box::new(
                    Ability::when_dies(Effect::exile(Objects::This))
                        .with_text("When this creature dies, exile it."),
                )),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever you cast a Dragon creature spell from your graveyard, it gains \"When this creature dies, exile it.\""),
    )
}
