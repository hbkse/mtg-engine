use crate::helpers::*;
use crate::ids::CAPTAIN_MARVEL_EARTHS_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Captain Marvel, Earth's Protector: Flash
// Flying, lifelink
// Power-up — {5}{W}{W}: Put a +1/+1 counter and an indestructible counter on Captain Marvel. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_MARVEL_EARTHS_PROTECTOR,
        "Captain Marvel, Earth's Protector",
        "{3}{W}{W}",
        &["Human", "Kree", "Hero"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{W}{W}")],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                put_counters(Objects::This, named("indestructible"), 1),
            ]),
        )
        .with_text("Power-up — {5}{W}{W}: Put a +1/+1 counter and an indestructible counter on Captain Marvel."),
    )
}
