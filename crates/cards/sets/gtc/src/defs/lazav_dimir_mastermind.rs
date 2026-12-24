use crate::ids::LAZAV_DIMIR_MASTERMIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lazav, Dimir Mastermind: Hexproof
// Whenever a creature card is put into an opponent's graveyard from anywhere, you may have Lazav become a copy of that card, except its name is Lazav, Dimir Mastermind, it's legendary in addition to its other types, and it has hexproof and this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZAV_DIMIR_MASTERMIND,
        "Lazav, Dimir Mastermind",
        "{U}{U}{B}{B}",
        &["Shapeshifter"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            // Rule 404.2: a token isn't a card.
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .with_type(CardType::Creature)
                    .token(false),
                FilterZone::Any,
            ),
            vec![],
            // Its last characteristics in the graveyard.
            Effect::Optional {
                effect: Box::new(Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Triggering,
                    except: CopyExceptions {
                        name: Some("Lazav, Dimir Mastermind".to_string()),
                        add_supertypes: vec![Supertype::Legendary],
                        add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                        ..Default::default()
                    },
                    keep_this_ability: true,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("Whenever a creature card is put into an opponent's graveyard from anywhere, you may have Lazav become a copy of that card, except its name is Lazav, Dimir Mastermind, it's legendary in addition to its other types, and it has hexproof and this ability."),
    )
}
