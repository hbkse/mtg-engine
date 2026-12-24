use crate::helpers::{creatures_you_control, opponents_creature};
use crate::ids::MASSACRE_GIRL_KNOWN_KILLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Massacre Girl, Known Killer: Menace
// Creatures you control have wither. (They deal damage to creatures in the form of -1/-1 counters.)
// Whenever a creature an opponent controls dies, if its toughness was less than 1, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASSACRE_GIRL_KNOWN_KILLER, "Massacre Girl, Known Killer", "{2}{B}{B}", &["Human", "Assassin"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Wither))
        .with_ability(
            // Rule 603.10a: its toughness as it last existed.
            Ability::triggered(
                Trigger::dies(opponents_creature().max_toughness(0)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature an opponent controls dies, if its toughness was less than 1, draw a card."),
        )
}
