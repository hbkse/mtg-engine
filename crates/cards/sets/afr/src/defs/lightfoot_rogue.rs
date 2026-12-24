use crate::ids::LIGHTFOOT_ROGUE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lightfoot Rogue: Sneak Attack — Whenever this creature attacks, roll a d20.
// 1—9 | This creature gains deathtouch until end of turn.
// 10—19 | It gets +1/+0 and gains deathtouch until end of turn.
// 20 | It gets +3/+0 and gains first strike and deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let gain = |k: Keyword| Effect::gain_keyword(Objects::This, k);
    CardDefinition::creature(
        LIGHTFOOT_ROGUE,
        "Lightfoot Rogue",
        "{1}{B}",
        &["Halfling", "Rogue"],
        2,
        1,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::when_attacks(Effect::roll_die(
            20,
            vec![
                (1, 9, gain(Keyword::Deathtouch)),
                (
                    10,
                    19,
                    Effect::seq(vec![Effect::pump_self(1, 0), gain(Keyword::Deathtouch)]),
                ),
                (
                    20,
                    20,
                    Effect::seq(vec![
                        Effect::pump_self(3, 0),
                        gain(Keyword::FirstStrike),
                        gain(Keyword::Deathtouch),
                    ]),
                ),
            ],
        ))
        .with_text("Sneak Attack — Whenever this creature attacks, roll a d20."),
    )
}
