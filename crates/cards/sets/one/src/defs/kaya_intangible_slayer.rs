use crate::helpers::*;
use crate::ids::KAYA_INTANGIBLE_SLAYER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaya, Intangible Slayer: Hexproof
// +2: Each opponent loses 3 life and you gain 3 life.
// 0: You draw two cards. Then each opponent may scry 1.
// −3: Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of it, except it's a 1/1 white Spirit creature with flying in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KAYA_INTANGIBLE_SLAYER,
        "Kaya, Intangible Slayer",
        "{3}{W}{W}{B}{B}",
        "Kaya",
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::loyalty(2, vec![], drain(3))
            .with_text("+2: Each opponent loses 3 life and you gain 3 life."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::scry(1)),
                    }),
                },
            ]),
        )
        .with_text("0: You draw two cards. Then each opponent may scry 1."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // "Wasn't": judged as it last existed on the battlefield.
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().subtype("Aura"),
                    })),
                    // Rule 608.2h: the permanent as it last existed on the
                    // battlefield (ruling: what it was copying), not the
                    // exiled card `Target(0)` now follows (400.7j).
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::named("exiled"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions {
                            power_toughness: Some((1, 1)),
                            set_colors: Some(vec![Color::White]),
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Spirit".into()],
                            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                            ..Default::default()
                        },
},
                ),
            ]),
        )
        .with_text("−3: Exile target creature or enchantment. If it wasn't an Aura, create a token that's a copy of it, except it's a 1/1 white Spirit creature with flying in addition to its other types."),
    )
}
