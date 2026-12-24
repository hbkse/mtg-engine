use crate::helpers::*;
use crate::ids::VIKYA_SCORCHING_STALWART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vikya, Scorching Stalwart: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// {4}{R}, {Q}, Discard a card: Vikya, Scorching Stalwart deals damage equal to its power to any target. If excess damage was dealt to a creature this way, draw a card. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIKYA_SCORCHING_STALWART, "Vikya, Scorching Stalwart", "{2}{W}", &["Human", "Warrior"], 2, 4)
        .legendary()
        .with_ability(Ability::training())
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}"), Cost::Untap, Cost::DiscardCard],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    }
                    .named("damaged"),
                    // Rule 120.4a: the excess damage; a planeswalker's
                    // doesn't count.
                    Effect::when(
                        Condition::All(vec![
                            Condition::Matches {
                                what: Objects::named("damaged"),
                                filter: ObjectFilter::creature(),
                            },
                            Condition::AmountAtLeast {
                                amount: Amount::excess_named("damaged"),
                                n: 1,
                            },
                        ]),
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("{4}{R}, {Q}, Discard a card: Vikya, Scorching Stalwart deals damage equal to its power to any target. If excess damage was dealt to a creature this way, draw a card."),
        )
}
