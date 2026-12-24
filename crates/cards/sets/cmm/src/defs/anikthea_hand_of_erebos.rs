use crate::helpers::*;
use crate::ids::ANIKTHEA_HAND_OF_EREBOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Anikthea, Hand of Erebos: Menace
// Other enchantment creatures you control have menace.
// Whenever Anikthea enters or attacks, exile up to one target non-Aura enchantment card from your graveyard. Create a token that's a copy of that card, except it's a 3/3 black Zombie creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANIKTHEA_HAND_OF_EREBOS, "Anikthea, Hand of Erebos", "{2}{W}{B}{G}", &["Demigod"], 4, 4)
        .legendary()
        .also_type(CardType::Enchantment)
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::grant(
            creatures_you_control()
                .other()
                .with(Predicate::Type(vec![CardType::Enchantment])),
            Keyword::Menace,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Enchantment)
                        .not_subtype("Aura")
                        .you_control(),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    token_copy(
                        Objects::named("exiled"),
                        CopyExceptions {
                            power_toughness: Some((3, 3)),
                            set_colors: Some(vec![Color::Black]),
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Zombie".to_string()],
                            ..Default::default()
                        },
                    ),
                ]),
            )
            .with_text("Whenever Anikthea enters or attacks, exile up to one target non-Aura enchantment card from your graveyard. Create a token that's a copy of that card, except it's a 3/3 black Zombie creature in addition to its other types."),
        )
}
