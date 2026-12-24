use crate::ids::FURY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fury: Double strike
// When this creature enters, it deals 4 damage divided as you choose among any number of target creatures and/or planeswalkers.
// Evoke—Exile a red card from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FURY, "Fury", "{3}{R}{R}", &["Elemental", "Incarnation"], 3, 3)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature_or_planeswalker().divided(4)],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            )
            .with_text("When this creature enters, it deals 4 damage divided as you choose among any number of target creatures and/or planeswalkers."),
        )
        .evoke_with(
            "",
            vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().you_own().color(Color::Red),
            )],
            "Exile a red card from your hand",
        )
}
