use crate::helpers::*;
use crate::ids::GAMMA_GROTESQUE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Gamma Grotesque: Vigilance (Attacking doesn't cause this creature to tap.)
// Power-up — {4}{G}{G}: Put three +1/+1 counters on this creature. Then draw a card for each creature you control with a counter on it. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAMMA_GROTESQUE, "Gamma Grotesque", "{2}{G}", &["Gamma", "Horror", "Villain"], 3, 3)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::power_up(
                vec![mana("{4}{G}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(3),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: count(creatures_you_control().with_any_counter()),
                    },
                ]),
            )
            .with_text("Power-up — {4}{G}{G}: Put three +1/+1 counters on this creature. Then draw a card for each creature you control with a counter on it."),
        )
}
