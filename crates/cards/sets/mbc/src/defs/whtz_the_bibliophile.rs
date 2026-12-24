use crate::helpers::*;
use crate::ids::WHTZ_THE_BIBLIOPHILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whtz, the Bibliophile: Rulebreaker — A deck with this commander has no maximum deck size.
// {3}, {T}: You draw a card and gain 1 life. This ability costs {3} less to activate if you had 200 or more cards in your starting deck.
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHTZ_THE_BIBLIOPHILE,
        "Whtz, the Bibliophile",
        "{1}{W}{U}",
        &["Homunculus"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::StartingDeckSize(PlayerRef::Controller),
                    n: 200,
                }),
                then: Box::new(Amount::Fixed(3)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![Effect::draw(1), Effect::gain_life(1)]),
            )
        })
        .with_text("{3}, {T}: You draw a card and gain 1 life. This ability costs {3} less to activate if you had 200 or more cards in your starting deck."),
    )
}
