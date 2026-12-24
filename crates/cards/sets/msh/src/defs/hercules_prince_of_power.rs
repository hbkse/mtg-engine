use crate::helpers::*;
use crate::ids::HERCULES_PRINCE_OF_POWER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hercules, Prince of Power: Power-up — {4}{G}: Put a +1/+1 counter on Hercules. He gains vigilance, indestructible, and haste until end of turn. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERCULES_PRINCE_OF_POWER,
        "Hercules, Prince of Power",
        "{2}{G}",
        &["Demigod", "Warrior", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("Power-up — {4}{G}: Put a +1/+1 counter on Hercules. He gains vigilance, indestructible, and haste until end of turn."),
    )
}
