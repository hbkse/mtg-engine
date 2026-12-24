use crate::helpers::*;
use crate::ids::LADY_LOKI_AGENT_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, DamageTo, Effect, ExileUntil, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::ObjectFilter;

// Lady Loki, Agent of Chaos: Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile cards from the top of your library until you exile a nonland card. Lady Loki deals damage to each opponent equal to the difference between that spell's mana value and that nonland card's mana value. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let that_card = || {
        Objects::Matching(
            ObjectFilter::card_in_exile()
                .not_type(CardType::Land)
                .among(Objects::named("exiled")),
        )
    };
    let less =
        |a: Amount, b: Amount| Amount::at_least_zero(Amount::Minus(Box::new(a), Box::new(b)));
    let spell = || Amount::named("spell");
    let card = || Amount::named("card");
    CardDefinition::creature(LADY_LOKI_AGENT_OF_CHAOS, "Lady Loki, Agent of Chaos", "{5}{R}", &["God", "Sorcerer", "Villain"], 5, 5)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Villain"),
                ]),
                1,
            ),
            vec![],
            Effect::seq(vec![
                // The spell's mana value as it is on the stack (rule 202.3e:
                // its X counts), before it's exiled.
                Effect::call_amount(
                    "spell",
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    },
                ),
                Effect::exile(Objects::Triggering),
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::card_in_exile().not_type(CardType::Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                // Rule 107.2: 0 if no nonland card was exiled.
                Effect::call_amount(
                    "card",
                    Amount::Aggregate {
                        over: that_card(),
                        what: Aggregate::TotalManaValue,
                    },
                ),
                // The difference: whichever is greater minus the other.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Minus(
                        Box::new(less(spell(), card())),
                        Box::new(Amount::Scaled(Box::new(less(card(), spell())), -1)),
                    ),
                },
                Effect::may_cast(that_card(), true),
            ]),
        )
        .with_text("Whenever you cast your first instant, sorcery, or Villain spell each turn, exile it, then exile cards from the top of your library until you exile a nonland card. Lady Loki deals damage to each opponent equal to the difference between that spell's mana value and that nonland card's mana value. You may cast that card without paying its mana cost."),
    )
}
