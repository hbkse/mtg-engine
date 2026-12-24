use crate::ids::THE_BINDING_OF_THE_TITANS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Binding of the Titans: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each player mills three cards.
// II — Exile up to two target cards from graveyards. For each creature card exiled this way, you gain 1 life.
// III — Return target creature or land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_BINDING_OF_THE_TITANS, "The Binding of the Titans", "{1}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(3),
                    }),
                },
            )
            .with_text("I — Each player mills three cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .with_type(CardType::Creature)
                                    .among(Objects::named("exiled")),
                            ),
                            what: Aggregate::Count,
                        },
                    },
                ]),
            )
            .with_text("II — Exile up to two target cards from graveyards. For each creature card exiled this way, you gain 1 life."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Creature, CardType::Land]),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("III — Return target creature or land card from your graveyard to your hand."),
        )
}
