use crate::helpers::*;
use crate::ids::CEMETERY_TAMPERING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Cemetery Tampering: Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// At the beginning of your upkeep, you may mill three cards. Then if there are twenty or more cards in your graveyard, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CEMETERY_TAMPERING, "Cemetery Tampering", "{2}{B}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::Optional {
                        effect: Box::new(Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(3),
                        }),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(ObjectFilter::card_in_graveyard().you_own()),
                            n: 20,
                        },
Effect::may_play_the_exiled_card(),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may mill three cards. Then if there are twenty or more cards in your graveyard, you may play the exiled card without paying its mana cost."),
        )
}
