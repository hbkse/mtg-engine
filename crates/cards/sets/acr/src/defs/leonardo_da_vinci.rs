use crate::helpers::*;
use crate::ids::LEONARDO_DA_VINCI;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leonardo da Vinci: {3}{U}{U}: Until end of turn, Thopters you control have base power and toughness X/X, where X is the number of cards in your hand.
// {2}{U}, {T}: Draw a card, then discard a card. If the discarded card was an artifact card, exile it from your graveyard. If you do, create a token that's a copy of it, except it's a 0/2 Thopter artifact creature with flying in addition to its other types.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is fixed as the ability resolves.
    let x = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::creature(
        LEONARDO_DA_VINCI,
        "Leonardo da Vinci",
        "{2}{U}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{U}")],
            vec![],
            Effect::set_base_power_toughness(
                Objects::Matching(ObjectFilter::permanent().subtype("Thopter").you_control()),
                x(),
                x(),
                true,
            ),
        )
        .with_text("{3}{U}{U}: Until end of turn, Thopters you control have base power and toughness X/X, where X is the number of cards in your hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                discard(1).named("discarded"),
                // Only from the graveyard: a card discarded elsewhere isn't
                // exiled, so nothing is created.
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .among(Objects::named("discarded"))
                        .with_type(CardType::Artifact),
                ))
                .named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // Rules 707.2, 707.9b, 707.9d.
                    Effect::CreateTokenCopies { attached_to: None,
                        tapped: false,
                        of: Objects::named("exiled"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: CopyExceptions {
                            power_toughness: Some((0, 2)),
                            add_types: vec![CardType::Artifact, CardType::Creature],
                            add_subtypes: strings(&["Thopter"]),
                            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                            ..Default::default()
                        },
                    },
                ),
            ]),
        )
        .with_text("{2}{U}, {T}: Draw a card, then discard a card. If the discarded card was an artifact card, exile it from your graveyard. If you do, create a token that's a copy of it, except it's a 0/2 Thopter artifact creature with flying in addition to its other types."),
    )
}
