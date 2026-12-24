use crate::helpers::*;
use crate::ids::GOLIATH_MASS_MANIPULATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Goliath, Mass Manipulator: Reach (This creature can block creatures with flying.)
// Power-up — {4}{G}: Put two +1/+1 counters on Goliath. Then draw a card for each creature you control with power 4 or greater. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLIATH_MASS_MANIPULATOR, "Goliath, Mass Manipulator", "{1}{G}", &["Human", "Scientist", "Hero"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::power_up(
                vec![mana("{4}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(2),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: count(creatures_you_control().min_power(4)),
                    },
                ]),
            )
            .with_text("Power-up — {4}{G}: Put two +1/+1 counters on Goliath. Then draw a card for each creature you control with power 4 or greater."),
        )
}
