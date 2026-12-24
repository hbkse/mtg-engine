use crate::helpers::*;
use crate::ids::SYDRI_GALVANIC_GENIUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Sydri, Galvanic Genius: {U}: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn.
// {W}{B}: Target artifact creature gains deathtouch and lifelink until end of turn.
pub fn card() -> CardDefinition {
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        SYDRI_GALVANIC_GENIUS,
        "Sydri, Galvanic Genius",
        "{W}{U}{B}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    // Rules 613.4b, 611.2d: its base power and toughness are its mana value
    // as this resolves.
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::object(artifact().not_type(CardType::Creature))],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mana_value(), mana_value())),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{U}: Target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ]),
        )
        .with_text("{W}{B}: Target artifact creature gains deathtouch and lifelink until end of turn."),
    )
}
