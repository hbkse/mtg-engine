use crate::helpers::*;
use crate::ids::HELLHOLE_RATS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Hellhole Rats: Haste
// When this creature enters, target player discards a card. This creature deals damage to that player equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELLHOLE_RATS, "Hellhole Rats", "{2}{B}{R}", &["Rat"], 2, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    discard_for(1, PlayerRef::Target(0)).named("discarded"),
                    // The discarded card's mana value, as it last existed.
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::named("discarded"),
                            what: Quantity::ManaValue,
                        },
                    },
                ]),
            )
            .with_text("When this creature enters, target player discards a card. This creature deals damage to that player equal to that card's mana value."),
        )
}
