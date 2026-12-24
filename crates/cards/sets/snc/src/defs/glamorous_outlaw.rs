use crate::helpers::*;
use crate::ids::GLAMOROUS_OUTLAW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glamorous Outlaw: When this creature enters, it deals 2 damage to each opponent and you scry 2.
// {2}, Exile this card from your hand: Target land gains "{T}: Add {U}, {B}, or {R}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLAMOROUS_OUTLAW,
        "Glamorous Outlaw",
        "{3}{U}{B}{R}",
        &["Vampire", "Rogue"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![damage_each_opponent(2), Effect::scry(2)]))
            .with_text("When this creature enters, it deals 2 damage to each opponent and you scry 2."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::ExileThisFromHand],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                // "This card" is the card the cost exiled (rule 400.7).
                Effect::UntilCast {
                    card: Objects::PaidForCost,
                    effect: Box::new(Effect::gain_ability(
                        Objects::Target(0),
                        tap_mana_ability(Effect::produce(ManaProduce::Choice {
                            options: vec![Blue, Black, Red],
                            count: 1,
                        })),
                    )),
                },
                Effect::MayPlay {
                    what: Objects::PaidForCost,
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("{2}, Exile this card from your hand: Target land gains \"{T}: Add {U}, {B}, or {R}\" until this card is cast from exile. You may cast this card for as long as it remains exiled."),
    )
}
