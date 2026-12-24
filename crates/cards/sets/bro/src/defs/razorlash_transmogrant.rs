use crate::helpers::*;
use crate::ids::RAZORLASH_TRANSMOGRANT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Restriction, StaticAbility};
use mtg_engine_core::card::Supertype;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Razorlash Transmogrant: This creature can't block.
// {4}{B}{B}: Return this card from your graveyard to the battlefield with a +1/+1 counter on it. This ability costs {4} less to activate if an opponent controls four or more nonbasic lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORLASH_TRANSMOGRANT,
        "Razorlash Transmogrant",
        "{2}",
        &["Zombie"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .not_supertype(Supertype::Basic)
                                .controlled_by_that_player(),
                        ),
                        n: 4,
                    }),
                }),
                then: Box::new(Amount::Fixed(4)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{4}{B}{B}")],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
            )
        })
        .with_text("{4}{B}{B}: Return this card from your graveyard to the battlefield with a +1/+1 counter on it. This ability costs {4} less to activate if an opponent controls four or more nonbasic lands."),
    )
}
