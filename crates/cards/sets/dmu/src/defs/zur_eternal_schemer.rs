use crate::helpers::*;
use crate::ids::ZUR_ETERNAL_SCHEMER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Zur, Eternal Schemer: Flying
// Enchantment creatures you control have deathtouch, lifelink, and hexproof.
// {1}{W}: Target non-Aura enchantment you control becomes a creature in addition to its other types and has base power and base toughness each equal to its mana value.
pub fn card() -> CardDefinition {
    let enchantment_creatures = || {
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Enchantment]))
            .you_control()
    };
    let grant = |keyword: Keyword| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: enchantment_creatures(),
            ability: Box::new(Ability::Keyword(keyword)),
        })
    };
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(
        ZUR_ETERNAL_SCHEMER,
        "Zur, Eternal Schemer",
        "{W}{U}{B}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(grant(Keyword::Deathtouch))
    .with_ability(grant(Keyword::Lifelink))
    .with_ability(grant(Keyword::Hexproof))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .not_subtype("Aura")
                    .you_control(),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mana_value(), mana_value())),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("{1}{W}: Target non-Aura enchantment you control becomes a creature in addition to its other types and has base power and base toughness each equal to its mana value."),
    )
}
