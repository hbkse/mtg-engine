use crate::ids::WONDER_MAN_HOLLYWOOD_HERO;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Wonder Man, Hollywood Hero: Flying
// Each power-up ability of permanents you control can be activated an additional time.
// Power-up — {5}{R}{R}: Put two +1/+1 counters on Wonder Man. (Activate each power-up ability only . . . once? Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WONDER_MAN_HOLLYWOOD_HERO,
        "Wonder Man, Hollywood Hero",
        "{3}{R}{R}",
        &["Human", "Performer", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::PowerUpAdditionalActivation))
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(
                ManaCost::parse("{5}{R}{R}").expect("a mana cost"),
            )],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Power-up — {5}{R}{R}: Put two +1/+1 counters on Wonder Man."),
    )
}
