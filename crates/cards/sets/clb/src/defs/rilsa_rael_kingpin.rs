use crate::helpers::*;
use crate::ids::RILSA_RAEL_KINGPIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rilsa Rael, Kingpin: Deathtouch
// When Rilsa Rael enters, you take the initiative.
// Whenever you attack, target attacking creature gains deathtouch until end of turn. If you've completed a dungeon, that creature also gets +5/+0 and gains first strike and menace until end of turn.
pub fn card() -> CardDefinition {
    let it = || Objects::Target(0);
    CardDefinition::creature(RILSA_RAEL_KINGPIN, "Rilsa Rael, Kingpin", "{3}{U}{B}", &["Human", "Rogue"], 2, 5)
        .legendary()
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::when_enters(Effect::take_the_initiative())
                .with_text("When Rilsa Rael enters, you take the initiative."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::seq(vec![
                    Effect::gain_keyword(it(), Keyword::Deathtouch),
                    Effect::when(
                        Condition::completed_dungeon(None),
                        Effect::seq(vec![
                            pump_and_grant(it(), 5, 0, Keyword::FirstStrike),
                            Effect::gain_keyword(it(), Keyword::Menace),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever you attack, target attacking creature gains deathtouch until end of turn. If you've completed a dungeon, that creature also gets +5/+0 and gains first strike and menace until end of turn."),
        )
}
