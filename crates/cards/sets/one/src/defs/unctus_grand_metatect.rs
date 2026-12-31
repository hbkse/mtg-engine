use crate::helpers::*;
use crate::ids::UNCTUS_GRAND_METATECT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Unctus, Grand Metatect: Other blue creatures you control have "Whenever this creature becomes tapped, draw a card, then discard a card."
// Other artifact creatures you control get +1/+1.
// {U/P}: Until end of turn, target creature you control becomes a blue artifact in addition to its other colors and types. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNCTUS_GRAND_METATECT,
        "Unctus, Grand Metatect",
        "{1}{U}{U}",
        &["Phyrexian", "Vedalken"],
        2,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().color(Color::Blue).other(),
        ability: Box::new(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                draw_then_discard(1, 1),
            )
            .with_text("Whenever this creature becomes tapped, draw a card, then discard a card."),
        ),
    }))
    .with_ability(Ability::anthem(
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{U/P}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_colors: vec![Color::Blue],
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{U/P}: Until end of turn, target creature you control becomes a blue artifact in addition to its other colors and types. Activate only as a sorcery."),
    )
}
