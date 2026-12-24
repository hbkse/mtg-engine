use crate::helpers::*;
use crate::ids::TAINTED_SPECTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, DamageTo, Effect, Objects, PlayerRef,
    ResolutionCost, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Tainted Specter: Flying
// {1}{B}{B}, {T}: Target player discards a card unless they put a card from their hand on top of their library. If that player discards a card this way, this creature deals 1 damage to each creature and each player. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAINTED_SPECTER,
        "Tainted Specter",
        "{3}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{B}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Target(0),
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::TopOfLibrary,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }),
                    payable: Some(one_exists(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Target(0),
                        count: Some(Amount::Fixed(1)),
                    }
                    .named("discarded"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::damage_at_once(
                            Objects::This,
                            vec![
                                (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(1)),
                                (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(1)),
                            ],
                        ),
                    ),
                ]))),
            },
        )
        .with_text("{1}{B}{B}, {T}: Target player discards a card unless they put a card from their hand on top of their library. If that player discards a card this way, this creature deals 1 damage to each creature and each player. Activate only as a sorcery."),
    )
}
