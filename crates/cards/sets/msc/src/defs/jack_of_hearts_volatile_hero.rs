use crate::helpers::*;
use crate::ids::JACK_OF_HEARTS_VOLATILE_HERO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Jack of Hearts, Volatile Hero: Flying, haste
// When Jack of Hearts dies, he deals damage equal to his power to each creature.
// Power-up — {4}{R}{R}: Discard your hand, then draw three cards. Put two +1/+1 counters on Jack of Hearts. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(JACK_OF_HEARTS_VOLATILE_HERO, "Jack of Hearts, Volatile Hero", "{1}{R}{R}", &["Alien", "Human", "Hero"], 2, 2)
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            // Rule 608.2h: as he last existed on the battlefield.
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        })
        .with_text("When Jack of Hearts dies, he deals damage equal to his power to each creature."),
    )
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{R}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(3),
                Effect::plus_one_counters_on_self(2),
            ]),
        )
        .with_text("Power-up — {4}{R}{R}: Discard your hand, then draw three cards. Put two +1/+1 counters on Jack of Hearts."),
    )
}
