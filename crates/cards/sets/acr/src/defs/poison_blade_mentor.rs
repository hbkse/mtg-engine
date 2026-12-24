use crate::ids::POISON_BLADE_MENTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Poison-Blade Mentor: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Whenever this creature attacks, another target Assassin you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POISON_BLADE_MENTOR, "Poison-Blade Mentor", "{1}{B}", &["Human", "Assassin"], 2, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Assassin")
                        .you_control()
                        .other(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            )
            .with_text("Whenever this creature attacks, another target Assassin you control gains deathtouch until end of turn."),
        )
}
