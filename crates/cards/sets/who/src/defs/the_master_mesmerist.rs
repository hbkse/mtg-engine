use crate::helpers::*;
use crate::ids::THE_MASTER_MESMERIST;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Master, Mesmerist: {T}: Target creature an opponent controls with power less than or equal to The Master's power gains skulk until end of turn. Goad it. (A creature with skulk can't be blocked by creatures with greater power.)
// Whenever a creature with skulk deals combat damage to one of your opponents, put a +1/+1 counter on The Master and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_MASTER_MESMERIST, "The Master, Mesmerist", "{2}{U}{B}", &["Time Lord", "Rogue"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(opponents_creature().max_power_amount(
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                ))],
                Effect::seq(vec![
                    Effect::gain_ability(Objects::Target(0), Ability::skulk()),
                    Effect::goad(Objects::Target(0)),
                ]),
            )
            .with_text("{T}: Target creature an opponent controls with power less than or equal to The Master's power gains skulk until end of turn. Goad it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature().with_keyword_ability(KeywordAbility::Skulk, true),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::seq(vec![plus_one(Objects::This, 1), Effect::draw(1)]),
            )
            .with_text("Whenever a creature with skulk deals combat damage to one of your opponents, put a +1/+1 counter on The Master and draw a card."),
        )
}
