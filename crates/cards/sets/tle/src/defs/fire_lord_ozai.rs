use crate::helpers::*;
use crate::ids::FIRE_LORD_OZAI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Effect, ManaProduce, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::mana::ManaType;

// Fire Lord Ozai: Whenever Fire Lord Ozai attacks, you may sacrifice another creature. If you do, add an amount of {R} equal to the sacrificed creature's power. Until end of combat, you don't lose this mana as steps end.
// {6}: Exile the top card of each opponent's library. Until end of turn, you may play one of those cards without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_LORD_OZAI,
        "Fire Lord Ozai",
        "{3}{B}",
        &["Human", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                // The sacrificed creature's power as it last existed (608.2h).
                then: Some(Box::new(Effect::UntilEndOfCombat(Box::new(
                    Effect::ProduceMana {
                        mana: ManaProduce::ChoiceCounted {
                            options: vec![ManaType::Red],
                            count: Amount::Quantity {
                                of: Objects::named("paid"),
                                what: Quantity::Power,
                            },
                        },
                        restriction: None,
                        rider: None,
                        persistent: true,
                    },
                )))),
                otherwise: None,
            },
        )
        .with_text("Whenever Fire Lord Ozai attacks, you may sacrifice another creature. If you do, add an amount of {R} equal to the sacrificed creature's power. Until end of combat, you don't lose this mana as steps end."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: PlayTerms {
                        up_to: Some(1),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("{6}: Exile the top card of each opponent's library. Until end of turn, you may play one of those cards without paying its mana cost."),
    )
}
