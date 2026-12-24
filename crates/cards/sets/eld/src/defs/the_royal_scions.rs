use crate::helpers::*;
use crate::ids::THE_ROYAL_SCIONS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Royal Scions: +1: Draw a card, then discard a card.
// +1: Target creature gets +2/+0 and gains first strike and trample until end of turn.
// −8: Draw four cards. When you do, The Royal Scions deals damage to any target equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(THE_ROYAL_SCIONS, "The Royal Scions", "{1}{U}{R}", "Will", 5)
        .legendary()
        .with_subtypes(&["Will", "Rowan"])
        .with_ability(Ability::loyalty(1, vec![], loot()).with_text("+1: Draw a card, then discard a card."))
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text("+1: Target creature gets +2/+0 and gains first strike and trample until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::seq(vec![
                    Effect::draw(4).named("drawn"),
                    // Rule 603.12: "when you do": only if four were drawn.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("drawn"),
                            n: 4,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: count(ObjectFilter::card_in_hand().you_control()),
                            }),
                        },
                    ),
                ]),
            )
            .with_text("−8: Draw four cards. When you do, The Royal Scions deals damage to any target equal to the number of cards in your hand."),
        )
}
